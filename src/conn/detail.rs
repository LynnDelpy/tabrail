//! What a row says in words (conn.rs, screen.rs): its state with the time its process has run (counted from its start on
//! every draw), and, after Enter, its details: the hops, each forward and whether its port is held, the pid, the age and the
//! tab. A pane too narrow for them in one row (the panel is 24 columns beside backup and btop in a window of 160, 60 in one of 231) wraps them at their ` · ` into the
//! rows above the last, at most half of the panel: what does not fit then is cut (the grown panel has room for all).
use super::rows::{Kind, Row, State};
use crate::ci::age::ago;

fn age(r: &Row, now: i64) -> String {
    if r.start > 0 { format!(" {}", ago(now - r.start)) } else { String::new() }
}

pub fn status(r: &Row, now: i64) -> String {
    match (r.kind, r.state) {
        (_, State::Down) => "down".into(),
        (Kind::Vpn, _) => "vpn up".into(),
        (Kind::Session, _) => format!("session{}", age(r, now)),
        (_, State::Degraded) => format!("degraded{}", age(r, now)),
        _ => format!("up{}", age(r, now)),
    }
}

/// What Enter shows of a row: `via hop-1 · :13390 → db-1:3389 not bound · pid 4242 · 19m · tab 3 infra`.
pub fn details(r: &Row, now: i64) -> String {
    let mut parts = Vec::new();
    if !r.chain.is_empty() {
        parts.push(format!("via {}", r.chain.join(", ")));
    }
    for (port, to, held) in &r.fwds {
        let to = if to.is_empty() { String::new() } else { format!(" → {to}") };
        parts.push(format!(":{port}{to} {}", if *held { "bound" } else { "not bound" }));
    }
    if r.pid > 0 {
        parts.push(format!("pid {}", r.pid));
    }
    if r.start > 0 {
        parts.push(ago(now - r.start));
    }
    if let Some((_, name)) = &r.tab {
        parts.push(format!("tab {name}"));
    }
    if parts.is_empty() {
        parts.push(status(r, now));
    }
    parts.join(" · ")
}

/// The details of `row` (shown after Enter) as the rows they take at the bottom of `room` rows, `width` columns each:
/// none when nothing is shown.
pub fn tail(row: Option<&Row>, width: usize, room: usize, now: i64) -> Vec<String> {
    let Some(row) = row else { return Vec::new() };
    let mut out = vec![String::new()];
    for part in details(row, now).split(" · ") {
        let now = out.last_mut().unwrap_or_else(|| unreachable!());
        if now.is_empty() {
            *now = part.into();
        } else if now.chars().count() + 3 + part.chars().count() <= width {
            now.push_str(" · ");
            now.push_str(part);
        } else {
            out.push(part.into());
        }
    }
    out.truncate((room / 2).max(1));
    out
}

/// `text` as the rows it takes at the bottom of `room` rows, `width` columns each, wrapped at its blanks (a question, a
/// message): up to half of the room, and when that is not enough the first rows go, the end of a question being the point.
pub fn wrap(text: &str, width: usize, room: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for word in text.split(' ') {
        let now = out.last_mut().unwrap_or_else(|| unreachable!());
        if now.is_empty() {
            *now = word.into();
        } else if now.chars().count() + 1 + word.chars().count() <= width {
            now.push(' ');
            now.push_str(word);
        } else {
            out.push(word.into());
        }
    }
    out.split_off(out.len().saturating_sub((room / 2).max(1)))
}

#[cfg(test)]
mod tests;
