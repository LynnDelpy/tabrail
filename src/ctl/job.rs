//! One command a panel's key runs (ctl.rs): the program and its arguments one by one (never one shell string), under
//! `timeout` in a session of its own, stdin `/dev/null`, its stdout and stderr one stream a thread of its own reads, 4 MiB of
//! it at most. The panel never waits: `poll` says where it stands, also when a process the command detached still holds the
//! stream (the exit code is the command's, the text what it printed by then). Dropping a job kills nothing: a hidden page or
//! a panel that ends does not stop a wrapper half way, `timeout` ends it at its limit, and what the command detached has
//! a session and a group of its own, which `timeout` never signals.
use std::io::{pipe, Read};
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

const CAP: usize = 4 << 20; // bytes of output kept
const DRAIN: Duration = Duration::from_millis(300); // after its exit: what a holder of the stream may still add

pub enum Out {
    Waiting,
    Done(i32, String), // it ended: its exit code (128 and the signal if it died of one) and what it printed
    Timeout,           // `timeout` ended it at its limit (code 124, or 137 after TERM did not), or it has not ended past it
    Flood,             // it printed more than the cap
}

pub struct Job {
    child: Option<Child>, // none once it is waited for
    rx: Receiver<Vec<u8>>,
    text: Vec<u8>,
    eof: bool,                    // nothing holds the stream any more
    ended: Option<(i32, Instant)>, // its exit code, and when it was seen
    deadline: Instant,
}

impl Job {
    /// `argv`: the program, then its arguments. TERM at `limit` (whole seconds), KILL a second later.
    pub fn start(argv: &[String], limit: Duration) -> Option<Job> {
        let (mut from, to) = pipe().ok()?;
        let fuse = limit.as_secs().to_string();
        let child = Command::new("setsid").args(["-w", "timeout", "-k", "1", &fuse]).args(argv)
            .stdin(Stdio::null()).stdout(to.try_clone().ok()?).stderr(to).spawn().ok()?;
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let (mut chunk, mut room, mut tx) = ([0u8; 8192], CAP + 1, Some(tx));
            while let Ok(n @ 1..) = from.read(&mut chunk) {
                let n = n.min(room);
                room -= n;
                if n > 0 && tx.as_ref().is_some_and(|tx| tx.send(chunk[..n].to_vec()).is_err()) {
                    tx = None; // the job is gone: read on all the same, a closed pipe would kill the command at its next write
                }
            } // past the cap it reads on and keeps nothing: a full pipe would stop the command
        });
        Some(Job { child: Some(child), rx, text: Vec::new(), eof: false, ended: None, deadline: Instant::now() + limit + Duration::from_secs(4) })
    }

    /// Where it stands.
    pub fn poll(&mut self) -> Out {
        loop {
            match self.rx.try_recv() {
                Ok(chunk) => self.text.extend(chunk),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.eof = true;
                    break;
                }
            }
        }
        if let Some(Ok(Some(st))) = self.child.as_mut().map(|c| c.try_wait()) {
            self.ended = Some((st.code().unwrap_or_else(|| 128 + st.signal().unwrap_or(0)), Instant::now()));
            self.child = None;
        }
        match self.ended {
            Some((code, at)) if self.eof || at.elapsed() > DRAIN => self.end(code),
            None if Instant::now() > self.deadline => Out::Timeout,
            _ => Out::Waiting,
        }
    }

    fn end(&self, code: i32) -> Out {
        match code {
            _ if self.text.len() > CAP => Out::Flood,
            124 | 137 => Out::Timeout,
            _ => Out::Done(code, String::from_utf8_lossy(&self.text).into_owned()),
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            std::thread::spawn(move || {
                let _ = child.wait(); // reaped when it ends, never killed
            });
        }
    }
}

#[cfg(test)]
mod tests;
