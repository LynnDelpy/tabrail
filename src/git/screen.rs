//! The git panel's screen (git.rs): a title row (`git` and the counts the source sends), a row for each pull request and
//! repo (a mark, the state, the repo or directory, the pull request's `#NUMBER title` or the branch and its note, the age counted
//! on every draw), then on the last row what the data's state says (`stale 2m`, as the CI panel's) and `+N more` for the rows
//! without room, or after Enter the row's URL or path.
use super::rows::{Row, State};
use crate::ci::{age::ago, screen::{last, Note}};
use crate::draw::{fg, fit};

fn mark(s: State) -> (&'static str, &'static str) {
    match s {
        State::Review => ("◉", "busy"),
        State::Failing => ("✗", "fail"),
        State::Changes => ("◐", "fail"),
        State::Approved => ("✓", "done"),
        State::Pending => ("◌", "dim"),
        State::Open => ("○", "tab"),
        State::Draft => ("·", "dim"),
        State::Dirty => ("●", "busy"),
        State::Ahead => ("↑", "tab"),
        State::Behind => ("↓", "tab"),
        State::Diverged => ("⇅", "fail"),
    }
}

/// What follows the name: a pull request's `#NUMBER title`, a repo's branch and its note.
fn text(r: &Row) -> String {
    if r.note.is_empty() { r.ref_.clone() } else { format!("{}  {}", r.ref_, r.note) }
}

/// The columns' widths: the name and the text, each as wide as its widest up to its share of the room, and the age.
fn widths(rows: &[&Row], width: usize, now: i64) -> [usize; 3] {
    let wide = |f: &dyn Fn(&Row) -> String| rows.iter().map(|r| f(r).chars().count()).max().unwrap_or(0);
    let age = wide(&|r| ago(now.saturating_sub(r.since)));
    let avail = width.saturating_sub(2 + 1 + 1 + 8 + 2 + 2 + 2 + age); // ❯ , the mark, the state, three gaps
    let name = wide(&|r| r.name.clone()).min(avail * 2 / 5);
    [name, wide(&text).min(avail.saturating_sub(name)), age]
}

fn line(r: &Row, on: bool, w: [usize; 3], now: i64) -> String {
    let (glyph, kind) = mark(r.state);
    format!("{}{}{}{glyph} {:<8}  {}{}  {}{}  {}{:>a$}\x1b[0m", fg("current"), if on { "❯ " } else { "  " }, fg(kind), r.state.word(),
            fg("tab"), fit(&r.name, w[0]), fg("dim"), fit(&text(r), w[1]), fg(kind), ago(now.saturating_sub(r.since)), a = w[2])
}

fn empty(note: &Note) -> &'static str {
    match note {
        Note::Unset => "no git source: set @tabrail_git to a command (README)",
        Note::First => "waiting for the first refresh",
        Note::Down(_) => "no rows yet",
        _ => "no pull requests, no unfinished repos",
    }
}

/// The panel's `height` lines: the title, the rows from `top` (the one at `at` marked while `has` the keyboard), the last row.
pub fn screen(rows: &[&Row], (at, top, has): (usize, usize, bool), (title, url): (&str, Option<&str>), note: &Note,
              (width, height): (usize, usize), now: i64) -> Vec<String> {
    let (width, body) = (width.saturating_sub(1), height.saturating_sub(2));
    let w = widths(rows, width, now);
    let mut lines = vec![format!("{}{}\x1b[0m", fg("current"), fit(&format!("git  {title}"), width))];
    lines.extend(rows.iter().enumerate().skip(top).take(body).map(|(i, r)| line(r, has && i == at, w, now)));
    if rows.is_empty() && body > 0 {
        lines.push(format!("{}{}\x1b[0m", fg("dim"), fit(&format!("  {}", empty(note)), width)));
    }
    if height <= 1 {
        lines.truncate(height); // the title alone, or nothing
        return lines;
    }
    lines.resize(height - 1, String::new());
    if height > 1 {
        lines.push(match url {
            Some(u) => format!("{}{}\x1b[0m", fg("current"), fit(u, width)),
            None => last(note, rows.len().saturating_sub(body), width),
        });
    }
    lines.truncate(height);
    lines
}

#[cfg(test)]
mod tests;
