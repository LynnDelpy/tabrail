//! ci/job.rs: the end of a command that is left running: TERM to its group, KILL a second later, and its drop.
use super::Job;
use std::process::Command;
use std::time::Duration;

impl Job {
    /// TERM to the group, KILL a second later, both from a thread (the panel's loop waits for neither), which also waits for
    /// the command if it has not been. Not once the stream is closed: nothing is left in the group then.
    pub(super) fn kill(&mut self) {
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
