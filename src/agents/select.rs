//! The agents panel's selection (agents.rs): the row `❯` marks, moved by the keys and the clicks that came in,
//! kept on its tab while the rows reorder, and the rows in view.
use super::rows::Entry;
use crate::control::Tmux;
use crate::input::{go::{self, Dir}, keys::Key};

pub struct Select {
    sel: String,      // the selected tab's window
    pub at: usize,    // and its row
    pub top: usize,   // the first row on screen
    pub has: bool,    // the panel holds the keyboard
    pub toward: Option<Dir>, // the panel the keyboard is asked to move to, until the loop has asked
}

impl Select {
    pub fn new(has: bool) -> Select {
        Select { sel: String::new(), at: 0, top: 0, has, toward: None }
    }

    /// The keys and clicks that came in, on the rows as last drawn, `bar` rows (grown.rs) under the panel's top. Enter
    /// or a left press shows a tab, and gives the keyboard to its Claude when the tab is split; one gone since is no error
    /// here, tmux tells the hub.
    pub fn input(&mut self, t: &mut Tmux, rows: &[Entry], bar: usize) {
        for key in std::mem::take(&mut t.keys) {
            let key = match go::route(key, self.at, rows.len()) {
                Ok(Key::Up | Key::Down | Key::Enter) if self.toward.is_some() => continue, // typed behind a move: not for this panel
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
                Key::Up => self.pick(rows, self.at.saturating_sub(1)),
                Key::Down => self.pick(rows, self.at + 1),
                Key::Enter => self.go(t, rows, self.at),
                Key::Left | Key::Right | Key::ArrowUp | Key::ArrowDown | Key::Char(_) => {} // routed above, and no letter is ours
            }
        }
        for click in std::mem::take(&mut t.clicks).iter().filter(|c| !c.right && !c.release && !c.motion) {
            if let Some(row) = self.row_at(click.row.saturating_sub(bar), rows.len()) {
                self.pick(rows, row);
                self.go(t, rows, row);
            }
        }
    }

    /// The row a click on screen line `line` (1-based) lands on, of `len` rows with `top` the first in view.
    fn row_at(&self, line: usize, len: usize) -> Option<usize> {
        Some(self.top + line.checked_sub(1)?).filter(|&row| row < len)
    }

    fn pick(&mut self, rows: &[Entry], row: usize) {
        self.at = row.min(rows.len().saturating_sub(1));
        self.sel = rows.get(self.at).map(|r| r.window.clone()).unwrap_or_default();
    }

    fn go(&self, t: &mut Tmux, rows: &[Entry], row: usize) {
        if let Some(r) = rows.get(row).filter(|r| is_id(&r.window)) {
            t.ask(&format!("select-window -t {}", r.window));
            if is_pane(&r.pane) {   // one command a reply (control mode), the window first
                t.ask(&format!("select-pane -Z -t {}", r.pane));
            }
        }
    }

    /// New rows: the selection stays on its tab (else on its row), and `height` rows are in view.
    pub fn follow(&mut self, rows: &[Entry], height: usize) {
        self.pick(rows, rows.iter().position(|r| r.window == self.sel).unwrap_or(self.at));
        self.top = self.top.min(self.at).min(rows.len().saturating_sub(height));
        self.top = self.top.max((self.at + 1).saturating_sub(height));
    }
}

/// A window id as tmux names them, `@` and digits: the rows come from tab-separated text in which a folder's name
/// (pane_current_path) is not ours, and this goes into a command line of tmux's.
fn is_id(w: &str) -> bool {
    w.strip_prefix('@').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// A pane id as tmux names them, `%` and digits: the same rule as for the window, for the pane a Claude tab's row names.
fn is_pane(p: &str) -> bool {
    p.strip_prefix('%').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests;
