//! The backup panel's selection (backup.rs), the git panel's twin: the row `❯` marks, moved by the keys and the presses that came in, kept on its
//! row's id while the rows reorder, the rows in view, and the note and URL Enter showed on the last row until the next move. The page of a
//! backup's items (open.rs) has one of its own: the same code over the items, whose Enter says the item's note and URL.
use super::rows::Row;
use crate::input::{go::{self, Dir}, keys::Key, Click};

pub struct Select {
    sel: String,          // the selected row's id
    pub at: usize,        // and its place
    pub top: usize,       // the first row on screen
    pub has: bool,        // the panel holds the keyboard
    pub text: Option<String>, // the note and URL Enter showed, until the selection moves or the row is gone
    pub want: Option<String>, // the id of the row whose page Enter asked for: the panel's loop opens it (open.rs)
    pub toward: Option<Dir>, // the panel the keyboard is asked to move to, until the loop has asked
    body: usize,          // the rows in view
}

impl Select {
    pub fn new(has: bool) -> Select {
        Select { sel: String::new(), at: 0, top: 0, has, text: None, want: None, toward: None, body: 0 }
    }

    /// The keys that came in, on the rows as last drawn. A key that moves takes the text off the last row, Enter on a list
    /// without rows does nothing, on a row with items asks for its page (the keys and moves behind it are dropped, the focus is not), else says its note and URL.
    pub fn input(&mut self, keys: Vec<Key>, rows: &[&Row]) {
        for key in keys {
            let key = match go::route(key, self.at, rows.len()) {
                Ok(Key::Up | Key::Down | Key::Enter | Key::Char(_)) if self.toward.is_some() || self.want.is_some() => continue, // typed behind a move or an Enter that opens
                Ok(key) => key,
                Err(dir) => {
                    if self.want.is_none() {
                        self.toward.get_or_insert(dir); // the first one stands; the panel's loop asks tmux (go.rs); none behind an Enter that opens
                    }
                    continue;
                }
            };
            match key {
                Key::In => self.has = true,
                Key::Out => self.has = false,
                Key::Up => self.pick(rows, self.at.saturating_sub(1), true),
                Key::Down => self.pick(rows, self.at + 1, true),
                Key::Enter => match rows.get(self.at) {
                    Some(r) if r.items > 0 => self.want = Some(r.id.clone()),
                    r => self.text = r.map(|r| said(r)),
                },
                Key::Esc | Key::Left | Key::Right | Key::ArrowUp | Key::ArrowDown | Key::Char(_) => {} // the page's, routed above, none of ours
            }
        }
    }

    /// The left presses that came in: a row selects. `bar` rows (grown.rs) and the title row are above the first.
    pub fn press(&mut self, clicks: &[Click], rows: &[&Row], bar: usize) {
        for c in clicks.iter().filter(|c| !c.right && !c.release && !c.motion) {
            let line = c.row.saturating_sub(bar).checked_sub(1).filter(|l| (1..=self.body).contains(l));
            if let Some(row) = line.map(|l| self.top + l - 1).filter(|&r| r < rows.len()) {
                self.pick(rows, row, true);
            }
        }
    }

    fn pick(&mut self, rows: &[&Row], row: usize, moved: bool) {
        self.at = row.min(rows.len().saturating_sub(1));
        self.sel = rows.get(self.at).map(|r| r.id.clone()).unwrap_or_default();
        if moved {
            self.text = None;
        }
    }

    /// New rows: the selection stays on its row (else on its place, and the URL goes), and `height` rows are in view.
    pub fn follow(&mut self, rows: &[&Row], height: usize) {
        self.body = height;
        let found = rows.iter().position(|r| r.id == self.sel);
        self.pick(rows, found.unwrap_or(self.at), found.is_none());
        self.top = self.top.min(self.at).min(rows.len().saturating_sub(height));
        self.top = self.top.max((self.at + 1).saturating_sub(height));
    }
}

/// What Enter says of a row or an item: its note, then its URL (`2 of 41 hosts failed · https://boards.example/backup-a`).
fn said(r: &Row) -> String {
    let parts: Vec<&str> = [r.note.as_str(), r.url.as_str()].into_iter().filter(|p| !p.is_empty()).collect();
    if parts.is_empty() { "no note, no URL".into() } else { parts.join(" · ") }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod opens;
