//! A press in the CI panel's rows (select.rs). tmux's own binding gives the pane the keyboard and passes the press on; here a
//! press on a row selects it, and a press on the row already selected opens it (open.rs), if the panel held the keyboard
//! before this press. The one that gave it never opens: tmux tells the panel it has the keyboard (ESC [ I) either side of the
//! press, so a press within `FOCUS` of the keyboard's coming in is that one.
use super::Select;
use crate::ci::runs::Run;
use crate::input::Click;
use std::time::Duration;

const FOCUS: Duration = Duration::from_millis(400);

impl Select {
    /// The row a press on screen line `line` (1-based, the back mark's row not counted) lands on, of `len` rows: none for a
    /// line past the rows in view (the last line, an empty area).
    fn row_at(&self, line: usize, len: usize) -> Option<usize> {
        Some(self.top + line.checked_sub(1)?).filter(|&row| row < len && line <= self.body)
    }

    /// The presses that came in (right ones, releases and moves are none of ours), `bar` rows (grown.rs) under the top.
    pub fn press(&mut self, clicks: &[Click], rows: &[&Run], bar: usize) {
        if self.open.is_some() {
            return; // a press on a stage does nothing
        }
        for click in clicks.iter().filter(|c| !c.right && !c.release && !c.motion) {
            let Some(row) = self.row_at(click.row.saturating_sub(bar), rows.len()) else { continue };
            let held = self.has && self.told.is_none_or(|at| at.elapsed() > FOCUS);
            let same = row == self.at;
            self.pick(rows, row);
            if held && same {
                self.want = rows.get(row).map(|r| (*r).clone());
            }
        }
    }
}

#[cfg(test)]
mod tests;
