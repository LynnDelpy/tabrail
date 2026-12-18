//! The open run (ci.rs, select.rs): a run of the list opened in place, its stages and its log, from the command the global
//! option @tabrail_ci_ctl names (`CMD detail URL`, `CMD log URL`: the option's words, then the verb and the run's URL as
//! arguments of their own, never a shell string). The stages are refreshed every 5 s while the run is running or queued (and
//! once more when it ends), the log the same while its view is open, one command at a time, killed with its children when the
//! view is left, the page hidden or the panel gone. A command that fails or hangs leaves what was read, `stale` with its age.
//! Without the option the view shows what the list gave. The run is the list's: it stays open, marked `gone`, when it leaves.
mod clean;
mod keys;
mod read;
mod screen;
pub(super) mod stage;

use super::job::{Job, Out};
pub use keys::ESC;
pub use read::ctl;
use super::runs::Run;
pub use screen::screen;
use stage::Stage;

/// One view's reads: when the last good one was (0: none yet), why the last try failed, when the next is due, and whether a
/// good one was started after the run was over (the last there is to be, or the third failed try for a run that is over).
#[derive(Default)]
pub struct Feed {
    pub at: i64,
    pub failed: Option<&'static str>,
    next: i64,
    over: bool,
    fails: u8, // tries in a row after the run was over that failed
}

pub struct Open {
    pub id: String,
    pub run: Run, // as the list last had it
    pub gone: bool,
    gone_at: i64, // when it left the list: its times stand still from then
    cmd: Option<Vec<String>>, // @tabrail_ci_ctl's words, none when it is unset
    pub log: bool,            // the log's view, else the stages'
    pub stages: Vec<Stage>,
    pub text: Vec<String>,
    pub feeds: [Feed; 2], // the stages' and the log's
    pub top: usize,       // the first stage in view
    pub back: usize,      // lines of the log below the view
    body: usize,          // rows for stages or log lines
    fetch: Option<(Job, bool)>, // the command that runs for the view shown, and whether the run was over when it started
    was_live: bool,
}

impl Open {
    pub fn new(run: Run, cmd: Option<Vec<String>>) -> Open {
        let was_live = run.state.live();
        Open { id: run.id.clone(), run, gone: false, gone_at: 0, cmd, log: false, stages: Vec::new(), text: Vec::new(),
               feeds: Default::default(), top: 0, back: 0, body: 0, fetch: None, was_live }
    }

    pub fn live(&self) -> bool {
        !self.gone && self.run.state.live()
    }

    /// Whether a read runs (the panel's loop looks for its end more often then).
    pub fn reading(&self) -> bool {
        self.fetch.is_some()
    }

    /// The time the screen counts from: now, but for a run that is gone, when it went.
    pub fn clock(&self, now: i64) -> i64 {
        if self.gone { self.gone_at } else { now }
    }

    /// Whether `@tabrail_ci_ctl` names a command.
    pub fn has_cmd(&self) -> bool {
        self.cmd.is_some()
    }

    /// The page is hidden: nothing runs, and a read starts at once when it is shown again.
    pub fn hide(&mut self) {
        self.fetch = None;
        self.feeds.iter_mut().for_each(|f| f.next = 0);
    }

    /// The list's run as of now, the running read's end, and a new read when it is due.
    pub fn tick(&mut self, rows: &[&Run], now: i64) {
        match rows.iter().find(|r| r.id == self.id) {
            Some(run) => (self.run, self.gone) = ((*run).clone(), false),
            None if !self.gone => (self.gone, self.gone_at) = (true, now),
            None => {}
        }
        if self.was_live && !self.live() {
            self.feeds.iter_mut().for_each(|f| f.next = 0); // it ended: once more, at once
        }
        self.was_live = self.live();
        if let Some((job, over)) = &mut self.fetch {
            let (out, over) = (job.poll(), *over);
            if matches!(out, Out::Waiting) {
                return;
            }
            self.fetch = None;
            self.settle(out, over, now);
        }
        if self.due(now) {
            self.start(now);
        }
    }
}

#[cfg(test)]
mod tests;
