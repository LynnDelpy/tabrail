//! The CI panel's command (ci.rs): `sh -c` on the option's text under a `timeout` of its own (a few seconds after the
//! panel's limit: what ends a command whose panel was killed), in a process group of its own so that a hang or a page
//! hidden takes its children along (TERM, and KILL a second later: a script cleans up after TERM), its output read to the
//! end by a thread of its own, so the panel never waits for it. Over 4 MiB the rest is dropped and the answer is no good.
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

const CAP: u64 = 4 << 20; // bytes of output

pub enum Out {
    Waiting,
    Done(bool, String), // it ended: exit status zero, and what it printed
    Timeout,            // it ran past its limit and was killed
}

pub struct Job {
    group: u32, // its process group, which is its pid
    rx: Receiver<(bool, String)>,
    deadline: Instant,
    over: bool, // it ended or was killed: nothing left to kill
}

impl Job {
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
            let mut text = Vec::new();
            let _ = (&mut pipe).take(CAP + 1).read_to_end(&mut text);
            let _ = std::io::copy(&mut pipe, &mut std::io::sink()); // the rest, so that it never blocks on a full pipe
            let ok = child.wait().is_ok_and(|s| s.success()) && text.len() as u64 <= CAP;
            let _ = tx.send((ok, String::from_utf8_lossy(&text).into_owned()));
        });
        Some(Job { group, rx, deadline: Instant::now() + limit, over: false })
    }

    /// Where it stands: past its limit it is killed, with its children.
    pub fn poll(&mut self) -> Out {
        match self.rx.try_recv() {
            Ok((ok, text)) => {
                self.over = true;
                Out::Done(ok, text)
            }
            Err(TryRecvError::Disconnected) => {
                self.over = true;
                Out::Done(false, String::new())
            }
            Err(TryRecvError::Empty) if Instant::now() > self.deadline => {
                self.kill();
                Out::Timeout
            }
            Err(TryRecvError::Empty) => Out::Waiting,
        }
    }

    /// TERM to the group, KILL a second later, both from a thread: the panel's loop waits for neither.
    fn kill(&mut self) {
        if !std::mem::replace(&mut self.over, true) {
            let group = self.group;
            std::thread::spawn(move || {
                let _ = Command::new("sh").args(["-c", &format!("kill -TERM -- -{group}")]).status();
                std::thread::sleep(Duration::from_secs(1));
                let _ = Command::new("sh").args(["-c", &format!("kill -KILL -- -{group} 2> /dev/null")]).status();
            });
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.kill(); // the page was hidden meanwhile: no command runs
    }
}

#[cfg(test)]
mod tests;
