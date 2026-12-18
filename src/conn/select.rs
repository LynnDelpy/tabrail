//! The connections panel's selection (conn.rs): the row `❯` marks, moved by the keys and the clicks that came in, kept on
//! its connection while the rows reorder, the rows in view, and whether Enter showed the details. Enter, or a left press on
//! a row, shows the details, and for a session goes to its tab too, as the agents panel does.
mod act;

use super::rows::Row;
use crate::{control::Tmux, ctl::Ctl};
use crate::input::{go::{self, Dir}, keys::Key};

pub struct Select {
    sel: String,        // the selected row's key
    pub at: usize,      // and its row
    pub top: usize,     // the first row on screen
    view: usize,        // and how many rows are in view: a line below them (the count, the details) is no row
    pub has: bool,      // the panel holds the keyboard
    pub detail: bool,   // Enter showed the details of the selected row, until the selection moves or the row is gone
    pub toward: Option<Dir>, // the panel the keyboard is asked to move to, until the loop has asked
    pub ctl: Ctl,       // `u` and `d`: the command that runs, the question and the last row's message (act.rs)
}

impl Select {
    pub fn new(has: bool) -> Select {
        Select { sel: String::new(), at: 0, top: 0, view: 0, has, detail: false, toward: None, ctl: Ctl::default() }
    }

    /// The keys and clicks that came in, on the rows as last drawn, `bar` rows (grown.rs) under the panel's top.
    pub fn input(&mut self, t: &mut Tmux, rows: &[Row], bar: usize) {
        for key in std::mem::take(&mut t.keys) {
            if self.ctl.take(key) {
                continue; // it answered the question that was open
            }
            let key = match go::route(key, self.at, rows.len()) {
                Ok(Key::Up | Key::Down | Key::Enter | Key::Char(_)) if self.toward.is_some() => continue, // typed behind a move: not for this panel
                Ok(key) => key,
                Err(dir) => {
                    self.toward.get_or_insert(dir); // the first one stands; the panel's loop asks tmux (go.rs)
                    continue;
                }
            };
            match key {
                Key::In => self.has = true,
                Key::Out => self.has = false,
                Key::Esc => {} // the panel's own (grown.rs)
                Key::Up => self.pick(rows, self.at.saturating_sub(1), true),
                Key::Down => self.pick(rows, self.at + 1, true),
                Key::Enter => self.show(t, rows, self.at),
                Key::Char(c) => self.act(t, rows, c),
                Key::Left | Key::Right | Key::ArrowUp | Key::ArrowDown => {} // routed above
            }
        }
        for click in std::mem::take(&mut t.clicks).iter().filter(|c| !c.right && !c.release && !c.motion) {
            if let Some(row) = self.row_at(click.row.saturating_sub(bar), rows.len()) {
                self.pick(rows, row, true);
                self.show(t, rows, row);
            }
        }
        self.ctl.tick(); // after the keys: a message the keys of this turn took off was not seen
    }

    /// The row a click on screen line `line` (1-based) lands on, of `len` rows with `top` the first in view.
    fn row_at(&self, line: usize, len: usize) -> Option<usize> {
        Some(self.top + line.checked_sub(1).filter(|l| *l < self.view)?).filter(|&row| row < len)
    }

    fn pick(&mut self, rows: &[Row], row: usize, moved: bool) {
        self.at = row.min(rows.len().saturating_sub(1));
        self.sel = rows.get(self.at).map(|r| r.key.clone()).unwrap_or_default();
        self.detail &= !moved;
        if moved {
            self.ctl.clear();
        }
    }

    /// The details of `row` on the last row; a session's tab is shown (a window id as tmux names them: it goes into a command).
    fn show(&mut self, t: &mut Tmux, rows: &[Row], row: usize) {
        self.detail = rows.get(row).is_some();
        let window = rows.get(row).and_then(|r| r.tab.as_ref()).map(|(w, _)| w.as_str()).filter(|w| is_id(w));
        if let Some(w) = window {
            t.ask(&format!("select-window -t {w}"));
        }
    }

    /// New rows: the selection stays on its connection (else on its row, and the details go), and `height` rows are in view.
    pub fn follow(&mut self, rows: &[Row], height: usize) {
        let found = rows.iter().position(|r| r.key == self.sel);
        self.pick(rows, found.unwrap_or(self.at), found.is_none());
        self.top = self.top.min(self.at).min(rows.len().saturating_sub(height));
        self.top = self.top.max((self.at + 1).saturating_sub(height));
        self.view = height;
    }
}

fn is_id(w: &str) -> bool {
    w.strip_prefix('@').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests;
