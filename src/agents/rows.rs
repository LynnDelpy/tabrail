//! The agents panel's rows (agents.rs): the session's Claude tabs in Alt+0's order, and what a row says.
use crate::draw::{fg, fit};
use crate::look::class::{self, Class};
use crate::model::{Tab, Wait};
use crate::status;

const WAITS: usize = 25; // @claude_waits, in model::FIELDS (@dash follows it)

pub struct Entry {
    pub window: String, // @4
    pub pane: String,   // %9: the Claude pane Enter gives the keyboard (`Tab::jump_pane`), empty for a tab of one pane
    pub(super) class: Class,       // what the chat is, its mark in front of the row (look/class.rs): a tab that runs claude has one
    pub(super) state: String,      // what the sidebar's row says right of the name
    pub(super) kind: &'static str, // and its colour
    pub(super) group: String,
    pub(super) topic: String,
    pub(super) note: String, // what a refused push or merge left on the chat (`push blocked, 2 commits`), after the topic: none for a chat with no mark
    pub(super) review: String, // the chat's pane (`Tab::chat`'s, which `pane` is not for a tab of one pane) where it has a mark: what `r` reviews, empty for none
}

/// The tabs with a content pane that runs claude, in tiers: waiting, done or failed, working, idle, by what the
/// row reads (the sidebar's own status, the session record's correction included, so a row sits where it
/// reads). In a tier by @claude_waits, the oldest first (none: last), then by window index, the order the
/// tabs come in. Alt+0 (tabrail-jump) walks the first two tiers by the raw @claude, as the hook wrote it.
pub fn list(tabs: &[Tab], now: i64) -> Vec<Entry> {
    let mut rows: Vec<((u8, u64), Entry)> = tabs.iter().filter(|t| t.claude_any).map(|t| {
        let (state, kind) = status::status(t, now);
        let tier = match kind { "wait" => 0, "done" | "fail" => 1, "busy" => 2, _ => 3 };
        let waits = t.field(WAITS).parse().unwrap_or(u64::MAX);
        ((tier, waits), Entry { window: t.id.clone(), pane: t.jump_pane().to_string(), class: class::of(t, now).unwrap_or(Class::Idle), state: clean(&state), kind, group: clean(&t.group), topic: clean(&t.name),
                                  note: t.wait.as_ref().map(Wait::note).unwrap_or_default(),
                                  review: t.wait.as_ref().and(t.chat()).map(|s| s.pane.clone()).unwrap_or_default() })
    }).collect();
    rows.sort_by_key(|(key, _)| *key);
    rows.into_iter().map(|(_, e)| e).collect()
}

/// `text` without control characters (a branch name read from a file can hold an escape sequence): nothing the
/// panel draws can steer its terminal.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// The widths the state and the group share over all rows, at most a third and a quarter of `width`.
fn widths(rows: &[Entry], width: usize) -> (usize, usize) {
    let wide = |f: fn(&Entry) -> &str| rows.iter().map(|e| f(e).chars().count()).max().unwrap_or(0);
    (wide(|e| &e.state).min(width / 3), wide(|e| &e.group).min(width / 4))
}

/// The topic and the note after it in `room` columns: the topic gives way to the note down to its first 8 characters, the note then to what is left.
fn topic_note(e: &Entry, room: usize) -> (String, String) {
    let (t, n) = (e.topic.chars().count(), e.note.chars().count());
    let topic: String = e.topic.chars().take(if n == 0 { room } else { room.saturating_sub(n + 2).max(t.min(8)).min(room) }).collect();
    let topic = if n == 0 { topic } else { topic.trim_end().to_string() };   // a cut ending in a space loses it, as in row.rs
    let left = room.saturating_sub(topic.chars().count() + 2);   // a note that does not fit ends in `…`, never in a fragment that reads as nothing
    let note: String = if left >= n { e.note.clone() } else { e.note.chars().take(left.saturating_sub(1)).chain("…".chars().take(left)).collect() };
    (topic, if note.is_empty() { note } else { format!("  {}{note}", fg("wait")) })
}

/// A row cut to `width`: `❯` if it is the selected one while the panel holds the keyboard, the chat's mark (`shapes`: a glyph of its own per class, else a dot,
/// look/class.rs), the state in the sidebar's colour, the group dimmed, the topic, then the note in the needs-you colour.
fn line(e: &Entry, mark: bool, (s, g): (usize, usize), width: usize, shapes: bool) -> String {
    let (topic, note) = topic_note(e, width.saturating_sub(s + g + 8));
    let (glyph, key) = class::mark(e.class, shapes);
    format!("{}{}{}{glyph} {}{}  {}{}  {}{topic}{note}\x1b[0m", fg("current"), if mark { "❯ " } else { "  " }, fg(key), fg(e.kind),
            fit(&e.state, s), fg("dim"), fit(&e.group, g), fg("tab"))
}

/// The panel's `height` lines, from row `top`: the one line of a session where no claude runs, else the rows,
/// the selected one (`at`) marked if `has` the keyboard, their marks in `shapes` if asked.
pub fn screen(rows: &[Entry], (at, top, has): (usize, usize, bool), (width, height): (usize, usize), shapes: bool) -> Vec<String> {
    let widths = widths(rows, width);
    let mut lines: Vec<String> = rows.iter().enumerate().skip(top).take(height)
        .map(|(i, e)| line(e, has && i == at, widths, width.saturating_sub(1), shapes)).collect();
    if rows.is_empty() {
        lines.push(none());
    }
    lines.resize(height, String::new());
    lines
}

fn none() -> String {
    format!("{}  no claude runs in this session\x1b[0m", fg("dim"))
}

#[cfg(test)]
mod tests;
