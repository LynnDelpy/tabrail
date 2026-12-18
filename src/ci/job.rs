//! The CI panel's command (ci.rs): a program and its arguments under a `timeout` of its own (a few seconds after the panel's
//! limit: what ends a command whose panel was killed), in a process group of its own so that a hang or a page hidden takes its
//! children along (TERM, and KILL a second later: a script cleans up after TERM), its output read by a thread of its own so
//! that the panel never waits for it. The answer comes when the command has ended and its output with it, or 300 ms after
//! the end if a process it left behind still holds the stream (an ssh master): that one is TERMed with the group, and one
//! that left it for a session of its own is no concern of the panel's. Over 4 MiB the rest is dropped and the answer is no good.
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

const CAP: usize = 4 << 20; // bytes of output kept
const DRAIN: Duration = Duration::from_millis(300); // after its end: what a holder of the stream may still add

pub enum Out {
    Waiting,
    Done(bool, String), // it ended: exit status zero, and what it printed
    Timeout,            // it ran past its limit and was killed
}

pub struct Job {
    group: u32, // its process group, which is its pid
    child: Option<Child>, // none once it is waited for
    rx: Receiver<Vec<u8>>,
    text: Vec<u8>,
    eof: bool,                      // nothing holds the stream any more
    ended: Option<(bool, Instant)>, // exit status zero, and when it was seen
    deadline: Instant,
    killed: bool,
}

impl Job {
    /// `command` for `sh -c`, TERM at `limit` (whole seconds) and KILL a second later.
    pub fn start(command: &str, limit: Duration) -> Option<Job> {
        Job::argv(&["sh", "-c", command].map(String::from), limit)
    }

    /// `argv`: a program and its arguments one by one, never joined into a shell string (the open run's `CMD detail URL`).
    pub fn argv(argv: &[String], limit: Duration) -> Option<Job> {
        let fuse = (limit.as_secs() + 3).to_string();
        let mut child = Command::new("timeout").args(["-k", "1", &fuse]).args(argv).process_group(0)
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let (group, mut pipe) = (child.id(), child.stdout.take()?);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let (mut chunk, mut room) = ([0u8; 8192], CAP + 1);
            while let Ok(n @ 1..) = pipe.read(&mut chunk) {
                let n = n.min(room);
                room -= n;
                if n > 0 && tx.send(chunk[..n].to_vec()).is_err() {
                    return; // the job is gone, and its group with it
                }
            } // past the cap it reads on and keeps nothing: a full pipe would stop the command
        });
        Some(Job { group, child: Some(child), rx, text: Vec::new(), eof: false, ended: None, deadline: Instant::now() + limit, killed: false })
    }

    /// Where it stands: past its limit it is killed, with its children.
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
        if let Some(Ok(Some(status))) = self.child.as_mut().map(|c| c.try_wait()) {
            (self.ended, self.child) = (Some((status.success(), Instant::now())), None);
        }
        match self.ended {
            Some((ok, at)) if self.eof || at.elapsed() > DRAIN => {
                self.kill(); // only what still holds the stream is left to kill
                Out::Done(ok && self.text.len() <= CAP, String::from_utf8_lossy(&self.text).into_owned())
            }
            None if Instant::now() > self.deadline => {
                self.kill();
                Out::Timeout
            }
            _ => Out::Waiting,
        }
    }

    /// TERM to the group, KILL a second later, both from a thread (the panel's loop waits for neither), which also waits for
    /// the command if it has not been. Not once the stream is closed: nothing is left in the group then.
    fn kill(&mut self) {
        if self.eof && self.child.is_none() || std::mem::replace(&mut self.killed, true) {
            return;
        }
        let (group, child) = (self.group, self.child.take());
        std::thread::spawn(move || {
            let _ = Command::new("sh").args(["-c", &format!("kill -TERM -- -{group} 2> /dev/null")]).status();
            std::thread::sleep(Duration::from_secs(1));
            let _ = Command::new("sh").args(["-c", &format!("kill -KILL -- -{group} 2> /dev/null")]).status();
            if let Some(mut child) = child {
                let _ = child.wait();
            }
        });
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.kill(); // the page was hidden meanwhile: no command runs
    }
}

#[cfg(test)]
mod tests;
