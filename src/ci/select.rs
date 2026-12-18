//! The CI panel's selection (ci.rs): the row `❯` marks, moved by the keys that came in, kept on its run while the rows
//! reorder, the rows in view, and the URL Enter showed.
use super::runs::Run;
use crate::input::{go::{self, Dir}, keys::Key};

pub struct Select {
    sel: String,          // the selected run's id
    pub at: usize,        // and its row
    pub top: usize,       // the first row on screen
    pub has: bool,        // the panel holds the keyboard
    pub url: Option<String>, // the URL Enter showed, until the selection moves or the run is gone
    pub toward: Option<Dir>, // the panel the keyboard is asked to move to, until the loop has asked
}

impl Select {
    pub fn new(has: bool) -> Select {
        Select { sel: String::new(), at: 0, top: 0, has, url: None, toward: None }
    }

    /// The keys that came in, on the rows as last drawn. A key that moves takes the URL off the last row, Enter on
    /// a row without rows does nothing.
    pub fn input(&mut self, keys: Vec<Key>, rows: &[&Run]) {
        for key in keys {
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
                Key::Up => self.pick(rows, self.at.saturating_sub(1), true),
                Key::Down => self.pick(rows, self.at + 1, true),
                Key::Enter => self.url = rows.get(self.at).map(|r| if r.url.is_empty() { "no URL".into() } else { r.url.clone() }),
                Key::Left | Key::Right | Key::ArrowUp | Key::ArrowDown | Key::Char(_) => {} // routed above, and no letter is ours
            }
        }
    }

    fn pick(&mut self, rows: &[&Run], row: usize, moved: bool) {
        self.at = row.min(rows.len().saturating_sub(1));
        self.sel = rows.get(self.at).map(|r| r.id.clone()).unwrap_or_default();
        if moved {
            self.url = None;
        }
    }

    /// New rows: the selection stays on its run (else on its row, and the URL goes), and `height` rows are in view.
    pub fn follow(&mut self, rows: &[&Run], height: usize) {
        let found = rows.iter().position(|r| r.id == self.sel);
        self.pick(rows, found.unwrap_or(self.at), found.is_none());
        self.top = self.top.min(self.at).min(rows.len().saturating_sub(height));
        self.top = self.top.max((self.at + 1).saturating_sub(height));
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod toward;
