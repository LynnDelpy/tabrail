//! The CI panel's selection (ci.rs): the row `❯` marks, moved by the keys that came in and the presses (press.rs), kept on its
//! run while the rows reorder, the rows in view; and the run Enter or a second press opens in place (open.rs), whose keys
//! these are while it is open.
use super::open::{Open, ESC};
use super::runs::Run;
use crate::ctl::Ctl;
use crate::input::{go::{self, Dir}, keys::Key};
mod act;
mod press;

pub struct Select {
    sel: String,          // the selected run's id
    pub at: usize,        // and its row
    pub top: usize,       // the first row on screen
    pub has: bool,        // the panel holds the keyboard
    pub toward: Option<Dir>, // the panel the keyboard is asked to move to, until the loop has asked
    pub want: Option<Run>,   // the run to open: ci.rs reads the command and opens it
    pub open: Option<Open>,  // the run open in place
    body: usize,          // the rows of the list in view
    shown: Vec<String>,   // the runs' ids as the list was last drawn: a press is on the run that was there (press.rs)
    pub ctl: Ctl,         // the restart or stop that runs, its question and its message (act.rs)
    pub cmd: Option<Option<Vec<String>>>, // @tabrail_ci_ctl's words as read for this turn's keys: none read, or the hub was lost
    pub width: usize,     // the panel's, for what a message says of a run
}

impl Select {
    pub fn new(has: bool) -> Select {
        Select { sel: String::new(), at: 0, top: 0, has, toward: None, want: None, open: None, body: 0, shown: Vec::new(), ctl: Ctl::default(), cmd: None, width: 80 }
    }

    /// The keys that came in, on the rows as last drawn. Enter on a list without rows does nothing; an open run takes the
    /// others (open/keys.rs), `←` is its way back.
    pub fn input(&mut self, keys: Vec<Key>, rows: &[&Run]) {
        for key in keys {
            if self.ctl.take(key) {
                continue; // it answered the question that was open
            }
            let key = if self.open.is_some() && key == Key::Left { ESC } else { key };
            let (at, len) = self.open.as_ref().map_or((self.at, rows.len()), |o| o.span());
            let key = match go::route(key, at, len) {
                Ok(Key::Up | Key::Down | Key::Enter | Key::Char(_)) if self.toward.is_some() || self.want.is_some() => continue, // behind a move or an Enter: not for this panel
                Ok(key) => key,
                Err(dir) => {
                    self.toward.get_or_insert(dir); // the first one stands; the panel's loop asks tmux (go.rs)
                    continue;
                }
            };
            match key {
                Key::In => self.has = true,
                Key::Out => self.has = false,
                Key::Char(c @ ('r' | 'c')) => self.act(rows, c),
                key if self.open.is_some() => {
                    if !self.open.as_mut().is_some_and(|o| o.key(key)) {
                        self.open = None;
                    }
                }
                Key::Esc => {} // the panel's own (grown.rs)
                Key::Up => self.pick(rows, self.at.saturating_sub(1)),
                Key::Down => self.pick(rows, self.at + 1),
                Key::Enter => self.want = rows.get(self.at).map(|r| (*r).clone()),
                Key::Left | Key::Right | Key::ArrowUp | Key::ArrowDown | Key::Char(_) => {} // routed above, and no other letter is ours
            }
        }
        self.ctl.tick(); // after the keys: a message the keys of this turn took off was not seen
    }

    fn pick(&mut self, rows: &[&Run], row: usize) {
        self.at = row.min(rows.len().saturating_sub(1));
        let sel = rows.get(self.at).map(|r| r.id.clone()).unwrap_or_default();
        if std::mem::replace(&mut self.sel, sel.clone()) != sel {
            self.ctl.clear(); // a move takes the question and the message off
        }
    }

    /// New rows: the selection stays on its run (else on its row), and `height` rows are in view.
    pub fn follow(&mut self, rows: &[&Run], height: usize) {
        (self.body, self.shown) = (height, rows.iter().map(|r| r.id.clone()).collect());
        self.pick(rows, rows.iter().position(|r| r.id == self.sel).unwrap_or(self.at));
        self.top = self.top.min(self.at).min(rows.len().saturating_sub(height));
        self.top = self.top.max((self.at + 1).saturating_sub(height));
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod toward;
#[cfg(test)]
mod opened;
