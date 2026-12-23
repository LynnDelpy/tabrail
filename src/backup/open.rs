//! A backup's page (backup.rs, select.rs): Enter on a row with `item` rows opens it in place, as the CI panel's open run in spirit. Its top line is the row's own,
//! under it the items (rows.rs `Table::items`: failed, late, running, each oldest first), and the selection of the items is the list's code over them (select.rs:
//! `j`, `k`, the wheel, the arrows with `↑` on the first item going to the panel above, a press, Enter's note and URL on the last row). `←` or Esc is the way back,
//! to the list whose selection stood where it was; a grown panel's Esc is the page's (grown.rs strips it first), so there only `←` goes back. A refresh that
//! takes the row away closes the page, one that leaves the row without items leaves it open and empty.
mod screen;

use super::{rows::Row, select::Select};
use crate::input::keys::Key;
pub use screen::screen;

/// Esc, as a key of its own where the panel is not grown: the page's way back (turn.rs turns it before grown.rs strips every Esc).
pub const ESC: Key = Key::Char('\u{1b}');

/// Esc is the page's way back (`ESC`) only while a page is open and the panel is not grown: a grown panel's Esc is the page's own, grown.rs strips it.
pub fn esc(keys: &mut [Key], paged: bool, big: bool) {
    if paged && !big {
        keys.iter_mut().filter(|k| **k == Key::Esc).for_each(|k| *k = ESC);
    }
}

pub struct Open {
    pub id: String,   // the backup whose items it lists
    pub page: Select, // their selection
}

impl Open {
    pub fn new(id: String, has: bool) -> Open {
        Open { id, page: Select::new(has) }
    }

    /// The keys that came in, on the items as last drawn: the page's own up to a way back (`←`, `ESC`), and then the keys behind it, which are the list's.
    /// None while the page stays.
    pub fn input(&mut self, keys: Vec<Key>, items: &[&Row]) -> Option<Vec<Key>> {
        let back = keys.iter().position(|k| *k == Key::Left || *k == ESC);
        self.page.input(keys[..back.unwrap_or(keys.len())].to_vec(), items);
        back.map(|i| keys[i + 1..].to_vec())
    }
}

#[cfg(test)]
mod tests;
