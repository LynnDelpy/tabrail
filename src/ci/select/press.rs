//! A press in the CI panel's rows (select.rs). tmux's own binding gives the pane the keyboard and passes the press on; here a
//! press on a row selects it, and a press on the row already selected opens it (open.rs), if the panel held the keyboard
//! before this press. The one that gave it never opens: control/focus.rs marks it (`with_in`) by the order the focus-in and the
//! press came in, so a fast second click opens. A press is on the run that was in the row when the list was drawn.
use super::Select;
use crate::ci::runs::Run;
use crate::input::Click;

impl Select {
    /// The row a press on screen line `line` (1-based, the back mark's row not counted) lands on: none for a line past the rows
    /// in view (the last line, an empty area).
    fn row_at(&self, line: usize) -> Option<usize> {
        Some(self.top + line.checked_sub(1)?).filter(|&row| row < self.shown.len() && line <= self.body)
    }

    /// The presses that came in (right ones, releases and moves are none of ours), `bar` rows (grown.rs) under the top.
    pub fn press(&mut self, clicks: &[Click], rows: &[&Run], bar: usize) {
        if self.open.is_some() {
            return; // a press on a stage does nothing
        }
        for click in clicks.iter().filter(|c| !c.right && !c.release && !c.motion) {
            let Some(id) = self.row_at(click.row.saturating_sub(bar)).and_then(|row| self.shown.get(row)).cloned() else { continue };
            let Some(row) = rows.iter().position(|r| r.id == id) else { continue }; // gone since: nothing to select
            let (held, same) = (self.has && !click.with_in, id == self.sel);
            self.pick(rows, row);
            if held && same {
                self.want = rows.get(row).map(|r| (*r).clone());
            }
        }
    }
}

#[cfg(test)]
mod tests;
