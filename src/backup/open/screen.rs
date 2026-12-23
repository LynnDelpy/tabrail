//! A backup's page, drawn (open.rs): the row's own line, then its items one row each (a mark, the name, the state, the age, and where there is room the item's note),
//! and on the last row Enter's note and URL, else what the data's state says (`stale 2m`, `+N more`), else `← back`.
use super::super::{rows::Row, screen::{frame, line, widths}};
use crate::ci::screen::Note;
use crate::draw::{fg, fit};

/// The panel's `(width, height)` lines for `row` and its `items`, the one at `at` marked while `has` the keyboard, `said` Enter's text.
pub fn screen(row: &Row, items: &[&Row], sel: (usize, usize, bool), said: Option<&str>, note: &Note, size: (usize, usize), now: i64) -> Vec<String> {
    let mut lines = frame(items, sel, ("", said, Some("← back".into())), note, size, now);
    if let Some(first) = lines.first_mut() {
        *first = line(row, false, widths(&[row], size.0.saturating_sub(1), now), now);
    }
    if items.is_empty() && lines.len() > 2 {
        lines[1] = format!("{}{}\x1b[0m", fg("dim"), fit(" no problems listed", size.0.saturating_sub(1)));
    }
    lines
}

#[cfg(test)]
mod tests;
