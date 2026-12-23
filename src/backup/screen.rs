//! The backup panel's screen (backup.rs): a title row (`backup` and the counts the source sends), a row for each backup (a mark, the name, the state, the
//! age counted on every draw, and where there is room what it covers and its note), then on the last row what the data's state says (`stale 2m`, as the CI
//! panel's) and `+N more` for the rows without room, or after Enter the row's note and URL, or where nothing else wants it `Enter: the N problems` while
//! the selected backup has items. The page of a backup's items (open/screen.rs) is the same frame under the backup's own line, an item's text its note.
use super::rows::{Row, State};
use crate::ci::{age::ago, screen::{last, Note}};
use crate::draw::{fg, fit};

fn mark(s: State) -> (&'static str, &'static str) {
    match s {
        State::Failed => ("✗", "fail"),
        State::Late => ("◔", "busy"),
        State::Running => ("↻", "tab"),
        State::Ok => ("✓", "dim"),
    }
}

/// What follows the age: what the backup covers, and its note (an item's `ref_` is its backup's id: its note alone).
fn text(r: &Row) -> String {
    if r.item {
        r.note.clone()
    } else if r.note.is_empty() { r.ref_.clone() } else { format!("{}  {}", r.ref_, r.note) }
}

/// The columns' widths: the name as wide as its widest and never wider than the room (a panel of 30 columns has room for the mark, a name, the
/// state and the age and no more), the age, and what is left, if it is twelve columns or more, for the text (a cut of four is no text).
pub(super) fn widths(rows: &[&Row], width: usize, now: i64) -> [usize; 3] {
    let wide = |f: &dyn Fn(&Row) -> String| rows.iter().map(|r| f(r).chars().count()).max().unwrap_or(0);
    let age = wide(&|r| ago(now.saturating_sub(r.since)));
    let avail = width.saturating_sub(2 + 1 + 1 + 2 + 7 + 2 + age); // ❯ , the mark and its gap, the name's gap, the state (7), the age's gap
    let name = wide(&|r| r.name.clone()).min(avail);
    let room = avail.saturating_sub(name + 2);
    [name, if room >= 12 { room.min(wide(&text)) } else { 0 }, age]
}

pub(super) fn line(r: &Row, on: bool, w: [usize; 3], now: i64) -> String {
    let (glyph, kind) = mark(r.state);
    let tail = if w[1] > 0 { format!("  {}{}", fg("dim"), fit(&text(r), w[1])) } else { String::new() };
    format!("{}{}{}{glyph} {}{}  {}{:<7}  {:>a$}{tail}\x1b[0m", fg("current"), if on { "❯ " } else { "  " }, fg(kind),
            fg("tab"), fit(&r.name, w[0]), fg(kind), r.state.word(), ago(now.saturating_sub(r.since)), a = w[2])
}

fn empty(note: &Note) -> &'static str {
    match note {
        Note::Unset => "set @tabrail_backup (README)", // one line of the panel's 29 columns: how to set it
        Note::First => "waiting for the source",
        Note::Down(_) => "no rows yet",
        _ => "no backups listed",
    }
}

/// What the first line of a frame is: the list's title, or a page's backup, drawn as a row whose columns the items share.
pub(super) enum Head<'a> {
    Title(&'a str),
    Row(&'a Row),
}

/// The list's `height` lines: the title, the rows from `top` (the one at `at` marked while `has` the keyboard), the last row.
pub fn screen(rows: &[&Row], sel: (usize, usize, bool), (title, said): (&str, Option<&str>), note: &Note, size: (usize, usize), now: i64) -> Vec<String> {
    let hint = rows.get(sel.0).filter(|r| r.items > 0).map(|r| format!("Enter: the {} problem{}", r.items, if r.items == 1 { "" } else { "s" }));
    frame(rows, sel, (Head::Title(&format!("backup  {title}")), said, hint), note, size, now)
}

/// The lines of the list and of a page: the head, the rows, and on the last row Enter's `said`, else what the data's state says and `+N more`, else (a fresh
/// answer and every row in view) the `hint`.
pub(super) fn frame(rows: &[&Row], (at, top, has): (usize, usize, bool), (head, said, hint): (Head, Option<&str>, Option<String>), note: &Note,
                    (width, height): (usize, usize), now: i64) -> Vec<String> {
    let (width, body) = (width.saturating_sub(1), height.saturating_sub(2));
    let all: Vec<&Row> = if let Head::Row(r) = head { std::iter::once(r).chain(rows.iter().copied()).collect() } else { rows.to_vec() };
    let w = widths(&all, width, now);
    let first = match head {
        Head::Title(title) => format!("{}{}\x1b[0m", fg("current"), fit(title, width)),
        Head::Row(r) => line(r, false, w, now),
    };
    let mut lines = vec![first];
    lines.extend(rows.iter().enumerate().skip(top).take(body).map(|(i, r)| line(r, has && i == at, w, now)));
    if rows.is_empty() && body > 0 {
        lines.push(format!("{}{}\x1b[0m", fg("dim"), fit(&format!(" {}", empty(note)), width)));
    }
    if height <= 1 {
        lines.truncate(height); // the head alone, or nothing
        return lines;
    }
    lines.resize(height - 1, String::new());
    lines.push(match (said, hint) {
        (Some(u), _) => format!("{}{}\x1b[0m", fg("current"), fit(u, width)),
        (None, Some(h)) if matches!(note, Note::Fresh) && rows.len() <= body => format!("{}{}\x1b[0m", fg("dim"), fit(&h, width)),
        _ => last(note, rows.len().saturating_sub(body), width),
    });
    lines.truncate(height);
    lines
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod hint;
