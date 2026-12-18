//! The CI panel's own keys (select.rs): `r` restarts the selected run (or the open one) if it is over, `c` stops it if it runs or
//! waits, after `stop NAME? y/n`; `@tabrail_ci_ctl`'s command runs as `CMD rerun URL` or `CMD cancel URL` (ctl.rs: one at a time,
//! never through a shell, in a session of its own that a hidden page does not end), and its last line is on the last row.
mod plan;

use super::Select;
use crate::ci::runs::Run;
use crate::input::keys::Key;
use plan::plan;

impl Select {
    /// The run `r` and `c` mean: the open one, else the selected.
    fn target(&self, rows: &[&Run]) -> Option<Run> {
        self.open.as_ref().map(|o| o.run.clone()).or_else(|| rows.get(self.at).map(|r| (*r).clone()))
    }

    /// `r` or `c`: a question, a command, or the reason for neither. `self.cmd` is the option as the panel read it for this turn's keys.
    pub(super) fn act(&mut self, rows: &[&Run], key: char) {
        if self.ctl.busy() {
            return;
        }
        let Some(run) = self.target(rows) else { return };
        let Some(cmd) = &self.cmd else { return self.ctl.say("tmux did not answer") }; // the hub was lost
        match plan(&run, key, cmd.as_ref(), self.width) {
            Err(why) => self.ctl.say(why),
            Ok((req, None)) => self.ctl.run(req),
            Ok((req, Some(question))) => self.ctl.ask(question, req),
        }
    }

    /// Esc is a key like another while a run is open or a question can be open, where the page is not grown (grown.rs takes it
    /// out of `keys` after this): the run's way back, the question's `no`.
    pub fn esc(&self, keys: &mut [Key], big: bool) {
        self.ctl.esc_for(keys, big, 'c');
        if self.open.is_some() && !big {
            keys.iter_mut().filter(|k| **k == Key::Esc).for_each(|k| *k = super::ESC);
        }
    }
}

#[cfg(test)]
mod tests;
