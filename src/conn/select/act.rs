//! The connections panel's own keys (select.rs): `u` and `d` take the selected row's ssh host up or down by the command
//! `@tabrail_conn_ctl` names (ctl.rs runs it: one at a time, never through a shell; tabrail never runs ssh itself). A row that
//! is no ssh host of the config, or is in the wrong state for the key, says why on the last row and runs nothing; `d` asks first.
mod plan;

use super::Select;
use crate::conn::rows::Row;
use crate::{control::Tmux, grown};
use plan::plan;

/// `@tabrail_conn_ctl` as words (the program, and any arguments it takes before ours), read through the hub each time: a
/// change needs no restart. None if the hub was lost.
fn command(t: &mut Tmux) -> Option<Vec<String>> {
    let reply = t.ask("display -p '|#{@tabrail_conn_ctl}'"); // always a bar: an unset option is one blank line, which the reply may drop
    Some(reply.first()?.strip_prefix('|')?.split_whitespace().map(String::from).collect())
}

impl Select {
    /// `u` (up) and `d` (down) on the selected row; any other letter is none of ours.
    pub(super) fn act(&mut self, t: &mut Tmux, rows: &[Row], c: char) {
        let up = match c { 'u' => true, 'd' => false, _ => return };
        let Some(row) = rows.get(self.at) else { return };
        if self.ctl.busy() {
            return;
        }
        let Some(cmd) = command(t) else { return self.ctl.say("tmux did not answer") };
        match plan(row, up, &cmd) {
            Err(why) => self.ctl.say(why),
            Ok((req, None)) => self.ctl.run(req),
            Ok((req, Some(question))) => self.ctl.ask(question, req),
        }
    }

    /// The page's Esc and back mark (grown.rs), after the Esc that answers a question is taken out of the page's reach.
    pub fn leave(&mut self, t: &mut Tmux, pane: &str, big: bool) {
        self.ctl.esc(&mut t.keys, big);
        grown::leave(t, pane, big);
    }
}
