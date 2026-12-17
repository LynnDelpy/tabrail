//! The connections panel's screen (conn.rs): a row for each connection, its mark (▲ up, ◐ degraded, ▼ down; down is dim,
//! and red for the egress pair), name, main port and state (detail.rs), then on the last row the count (`3 up  1 down`) and
//! `+N more` for the rows without room, or, after Enter, the selected row's details over as many rows as they take.
use super::detail::status;
use super::rows::{Kind, Row, State};
use crate::draw::{fg, fit};

fn line(r: &Row, on: bool, w: (usize, usize), width: usize, now: i64) -> String {
    if width < 5 {
        return String::new(); // not even the mark fits
    }
    let (mark, color) = match (r.state, r.kind) {
        (State::Up, _) => ("▲", "done"),
        (State::Degraded, _) => ("◐", "busy"),
        (_, Kind::Egress) => ("▼", "fail"),
        _ => ("▼", "dim"),
    };
    let port = r.port.map_or(String::new(), |p| format!(":{p}"));
    let name = if r.state == State::Down { fg("dim") } else { fg("tab") };
    let rest = fit(&format!("{}  {port:<pw$}  {}", fit(&r.name, w.0), status(r, now), pw = w.1), width.saturating_sub(5));
    format!("{}{}{}{mark}  {name}{rest}\x1b[0m", fg("current"), if on { "❯ " } else { "  " }, fg(color))
}

fn last(rows: &[Row], more: usize, width: usize) -> String {
    let n = |s: State| rows.iter().filter(|r| r.state == s).count();
    let count: String = [(n(State::Up), "up"), (n(State::Degraded), "degraded"), (n(State::Down), "down")].iter()
        .filter(|(n, name)| *n > 0 || *name == "up").map(|(n, name)| format!("{n} {name}")).collect::<Vec<_>>().join("  ");
    let more: String = if more > 0 { format!("+{more} more").chars().take(width).collect() } else { String::new() };
    let count: String = count.chars().take(width.saturating_sub(more.chars().count() + 2)).collect(); // what +N more leaves
    let gap = width.saturating_sub(count.chars().count() + more.chars().count());
    format!("{}{count}{}{}{more}\x1b[0m", fg("dim"), " ".repeat(gap), fg("dim"))
}

/// The panel's `height` lines: the rows from `top` (the one at `at` marked while `has` the keyboard) over the last row, or over
/// the `tail` (the details, when shown: it takes as many rows as it has).
pub fn screen(rows: &[Row], (at, top, has): (usize, usize, bool), tail: &[String], (width, height): (usize, usize), now: i64) -> Vec<String> {
    let (width, taken) = (width.saturating_sub(1), tail.len().max(1).min(height));
    let body = height - taken;
    let wide = |f: &dyn Fn(&Row) -> usize| rows.iter().map(f).max().unwrap_or(0);
    let w = (wide(&|r| r.name.chars().count()).min(width / 3), wide(&|r| r.port.map_or(0, |p| p.to_string().len() + 1)));
    let mut lines: Vec<String> = rows.iter().enumerate().skip(top).take(body).map(|(i, r)| line(r, has && i == at, w, width, now)).collect();
    lines.resize(body, String::new());
    if tail.is_empty() && height > 0 {
        lines.push(last(rows, rows.len().saturating_sub(body), width));
    }
    lines.extend(tail.iter().take(taken).map(|text| format!("{}{}\x1b[0m", fg("current"), fit(text, width))));
    lines
}

#[cfg(test)]
mod tests;
