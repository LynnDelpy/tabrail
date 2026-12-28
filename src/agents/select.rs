//! The agents panel's selection (agents.rs): the row `❯` marks, moved by the keys and the clicks that came in,
//! kept on its tab while the rows reorder, and the rows in view.
use super::rows::Entry;
use crate::control::Tmux;
use crate::input::go::Dir;
use std::time::Instant;

pub struct Select {
    sel: String,      // the selected tab's window
    pub at: usize,    // and its row
    pub top: usize,   // the first row on screen
    pub has: bool,    // the panel holds the keyboard
    pub toward: Option<Dir>, // the panel the keyboard is asked to move to, until the loop has asked
    reviewed: Option<Instant>, // when `r` last asked for a review: a held key asks once a second at most
}

impl Select {
    pub fn new(has: bool) -> Select {
        Select { sel: String::new(), at: 0, top: 0, has, toward: None, reviewed: None }
    }

    /// The keys and clicks that came in, on the rows as last drawn, `bar` rows (grown.rs) under the panel's top. Enter
    /// or a left press shows a tab, and gives the keyboard to its Claude when the tab is split; one gone since is no error
    /// here, tmux tells the hub. `r` on a row whose chat has a mark reviews it (keys.rs, review.rs); no other letter is ours.
    pub fn input(&mut self, t: &mut Tmux, rows: &[Entry], bar: usize, pane: &str) {
        for key in std::mem::take(&mut t.keys) {
            for cmd in self.key(key, rows, pane, Instant::now()) {
                t.ask(&cmd);
            }
        }
        for click in std::mem::take(&mut t.clicks).iter().filter(|c| !c.right && !c.release && !c.motion) {
            if let Some(row) = self.row_at(click.row.saturating_sub(bar), rows.len()) {
                self.pick(rows, row);
                for cmd in self.go(rows, row) {
                    t.ask(&cmd);
                }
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

    /// The commands that show row `row`'s tab: its window, then its Claude pane behind it (one command a reply, control mode).
    fn go(&self, rows: &[Entry], row: usize) -> Vec<String> {
        let Some(r) = rows.get(row).filter(|r| is_id(&r.window)) else { return Vec::new() };
        let mut cmds = vec![format!("select-window -t {}", r.window)];
        if is_pane(&r.pane) {
            cmds.push(format!("select-pane -Z -t {}", r.pane));
        }
        cmds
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

mod keys;
mod review;
#[cfg(test)]
mod tests;
