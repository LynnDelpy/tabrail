//! The CI panel's screen (ci.rs): a row for each run, its mark, name, branch or PR, stage if there is one and the time
//! it has run (counted from its start on every draw) or its result, then on the last row what the data's state
//! says (`stale 2m`, the command's failure) and `+N more` for the rows without room (above and below). Enter opens the
//! selected run in place (open.rs).
use super::age::{ago, elapsed};
use super::runs::{Run, State};
use crate::draw::{fg, fit};

pub enum Note {
    Unset,         // @tabrail_ci names no command
    First,         // none has answered yet
    Fresh,
    Stale(i64),    // the command failed or hangs, or no answer for long: the age of the data
    Down(&'static str), // and no answer ever: why
    Say(String),   // what a command of ours says (ctl.rs): it takes the row
}

pub(super) fn mark(s: State) -> (&'static str, &'static str) {
    match s {
        State::Running => ("⟳", "busy"),
        State::Queued => ("◌", "dim"),
        State::Passed => ("✓", "done"),
        State::Failed => ("✗", "fail"),
        State::Cancelled => ("⊘", "dim"),
    }
}

fn right(r: &Run, now: i64) -> String {
    match r.state {
        State::Running | State::Queued => elapsed(now - r.start),
        State::Passed => "passed".into(),
        State::Failed => "failed".into(),
        State::Cancelled => "cancelled".into(),
    }
}

/// The rows' columns: name, branch, stage and the time or result, each as wide as its widest up to its share of the
/// room, so that the last is never cut off.
pub(super) fn widths(rows: &[&Run], width: usize, now: i64) -> [usize; 4] {
    let wide = |f: &dyn Fn(&Run) -> String| rows.iter().map(|r| f(r).chars().count()).max().unwrap_or(0);
    let time = wide(&|r| right(r, now));
    let stage = wide(&|r| r.stage.clone());
    let avail = width.saturating_sub(2 + 1 + 2 + 2 + 2 + time + if stage > 0 { 2 } else { 0 }); // ❯ , mark, three gaps
    let name = wide(&|r| r.name.clone()).min(avail * 2 / 5);
    let branch = wide(&|r| r.branch.clone()).min(avail.saturating_sub(name) / 2);
    [name, branch, stage.min(avail.saturating_sub(name + branch)), time]
}

pub(super) fn line(r: &Run, on: bool, w: [usize; 4], now: i64) -> String {
    let (glyph, kind) = mark(r.state);
    let stage = if w[2] > 0 { format!("  {}", fit(&r.stage, w[2])) } else { String::new() };
    format!("{}{}{}{glyph}  {}{}  {}{}{stage}  {}{:>t$}\x1b[0m", fg("current"), if on { "❯ " } else { "  " }, fg(kind),
            fg("tab"), fit(&r.name, w[0]), fg("dim"), fit(&r.branch, w[1]), fg(kind), right(r, now), t = w[3])
}

pub(crate) fn last(note: &Note, more: usize, width: usize) -> String {
    if let Note::Say(text) = note {
        return format!("{}{}\x1b[0m", fg("current"), fit(text, width));
    }
    let left = match note {
        Note::Stale(age) => format!("stale {}", ago(*age)),
        Note::Down(why) => why.to_string(),
        _ => String::new(),
    };
    let left: String = left.chars().take(width.saturating_sub(10)).collect(); // what +N more leaves
    let more = if more > 0 { format!("+{more} more") } else { String::new() };
    let gap = width.saturating_sub(left.chars().count() + more.chars().count());
    format!("{}{left}{}{}{more}\x1b[0m", fg("fail"), " ".repeat(gap), fg("dim"))
}

fn empty(note: &Note) -> &'static str {
    match note {
        Note::Unset => "no CI source: set @tabrail_ci to a command (README)",
        Note::First => "waiting for the first refresh",
        Note::Down(_) => "no runs yet",
        _ => "no running runs, none finished in the last 15 minutes",
    }
}

/// The panel's `height` lines: the rows from `top` (the one at `at` marked while `has` the keyboard) over the last row.
pub fn screen(rows: &[&Run], (at, top, has): (usize, usize, bool), note: &Note, (width, height): (usize, usize), now: i64) -> Vec<String> {
    let (width, body) = (width.saturating_sub(1), height.saturating_sub(1));
    let w = widths(rows, width, now);
    let mut lines: Vec<String> = rows.iter().enumerate().skip(top).take(body).map(|(i, r)| line(r, has && i == at, w, now)).collect();
    if rows.is_empty() && body > 0 {
        lines.push(format!("{}  {}\x1b[0m", fg("dim"), empty(note)));
    }
    lines.resize(body, String::new());
    if height > 0 {
        lines.push(last(note, rows.len().saturating_sub(body), width));
    }
    lines
}

#[cfg(test)]
mod tests;
