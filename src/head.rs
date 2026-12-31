//! A group's header row: its guides on the sidebar's background (tree.rs), fold arrow and name (no
//! icon), its timer right after the name, then a folded group's tab count, bold on the group's tint
//! from the arrow to the row's end. At the end a dim + one column in from the edge adds a subgroup
//! (none for Default), and without a timer a dim ▷ two left of it starts one; neither for a name
//! clean() changes (it cannot travel through tmux's command strings: drag.rs folds there). The count
//! goes first (shown whole or not at all), then the name is cut; never the guides, the time, the ▷ or
//! the +. A folded group that hides a chat needing the user ends its count in the needs-you mark (`marked`).
use crate::draw::tree::Lead;
use crate::draw::{fg, fit, rgb};
use crate::groups::Group;
use crate::menu::clean;

/// The ▷: Nerd Font nf-cod-play, an outlined triangle centred on the text (the terminal's MesloLGS NF
/// draws its own ▷ on the baseline, too low); one column in tmux.
pub const START: &str = "\u{eb2c}";

/// The + that adds a subgroup, one column in from the row's end (Default has none).
const PLUS: &str = "+";

/// The row at `width` after `lead` for a group of `n` tabs (its subgroups' included), `fold`ed or not;
/// `time` the timer's label and colour (timer.rs). The time's colour sets the foreground alone: the
/// tint and bold go on past it. With it the first and last column of the time (1-based, one per char,
/// its marker included, the lead's columns counted) for a click, without one the ▷'s column as both;
/// then the +'s column.
pub fn row(group: &Group, lead: &Lead, fold: bool, n: usize, time: Option<(String, &str)>,
           width: usize) -> (String, Option<(usize, usize)>, Option<usize>) {
    marked(group, lead, fold, n, time, width, None)
}

/// `row` with the needs-you `mark` (glyph and palette key, look/class.rs) of a folded group whose hidden chat waits for the user (draw/attention.rs): a
/// space and the glyph after the count, before the ▷ and the +. The name gives way to it first, and it is drawn only where the name keeps 8 characters
/// (a shorter one whole), the rule `⇡2` has in row.rs; else the row is `row`'s, byte for byte. The count goes before the mark.
pub fn marked(Group { name, tint, .. }: &Group, lead: &Lead, fold: bool, n: usize, time: Option<(String, &str)>,
              width: usize, mark: Option<(&str, &str)>) -> (String, Option<(usize, usize)>, Option<usize>) {
    let len = |s: &str| s.chars().count();
    let clean = clean(name) == *name;
    let start = if time.is_none() && clean { START } else { "" };
    let plus = if name == "Default" { " " } else { PLUS }; // Default's column blank: its ▷ where the others' is
    // never cut: a space and the ▷, a space, the + and the pad off the pane's border
    let end = if !clean { String::new() } else if start.is_empty() { format!(" {plus} ") } else { format!(" {start} {plus} ") };
    let (time, kind) = time.unwrap_or_default();
    let gap = if time.is_empty() { "" } else { " " }; // in the name's colour: the time's starts at its marker
    let (right, ind) = (len(&time) + len(&end), lead.cols + lead.pad);
    let full = format!("{} {name}", if fold { "▸" } else { "▾" });
    // the mark's two columns come off the name's room, and only where the name keeps its 8 (all of a shorter one) with them gone
    let mark = mark.filter(|_| width.saturating_sub(ind + len(gap) + right + 2) >= len(&full).min(10));
    let (mk, right) = (mark.map_or(0, |_| 2), right + mark.map_or(0, |_| 2));
    let room = width.saturating_sub(ind + len(gap) + right);
    // a cut ending in a space loses it: no double space before the time
    let head = if len(&full) > room { full.chars().take(room).collect::<String>().trim_end().into() } else { full };
    let head = head + gap;
    let count = if fold && n > 0 { format!("  {n} tab{}", if n == 1 { "" } else { "s" }) } else { String::new() };
    let room = width.saturating_sub(ind + len(&head) + right);
    let count = fit(if len(&count) <= room { &count } else { "" }, room);
    let tint = band(tint);
    let at = ind + len(&head) + len(&time) + len(&count) + mk; // the end's first column, less one
    let span = (!time.is_empty()).then(|| (ind + len(&head) + 1, ind + len(&head) + len(&time)));
    let span = span.or((!start.is_empty()).then_some((at + 2, at + 2)));
    let plus = (!end.is_empty() && plus == "+").then_some(at + len(&end) - 1);
    let (text, dim) = (fg("text"), fg("dim"));
    let lead = format!("{}{}", lead.text, " ".repeat(lead.pad));
    let mark = mark.map_or(String::new(), |(glyph, key)| format!("{} {glyph}", fg(key)));
    (format!("{lead}{tint}{text}\x1b[1m{head}{}{time}{text}{count}{mark}{dim}{end}\x1b[0m", fg(kind)), span, plus)
}

/// A header `row` drew without its ▷ and +, as a dragged group's ghost shows it (ghost/group.rs): a
/// ghost answers no click, and the columns `row` kept for them stay blank, so its name and its count
/// sit where a drawn row has them. `time`: that row was drawn with one, so it has no ▷.
pub fn ghost(line: &str, name: &str, time: bool) -> String {
    let end = match (clean(name) == *name, time) {
        (false, _) => String::new(), // a name clean() changes has neither
        (true, true) => format!(" {PLUS} "),
        (true, false) => format!(" {START} {PLUS} "),
    };
    // the last one: a group named + has it in its name too
    match line.rfind(&end).filter(|_| !end.is_empty()) {
        None => line.into(),
        Some(at) => format!("{}{}{}", &line[..at], " ".repeat(end.chars().count()), &line[at + end.len()..]),
    }
}

/// The tint band behind a header from its fold arrow: none without a tint.
fn band(tint: &str) -> String {
    tint.strip_prefix('#').map(|h| rgb(48, h)).unwrap_or_default()
}

mod lit;
pub use lit::lit;
#[cfg(test)]
use lit::lit_in; // the tests' own path (tests/lit.rs)

#[cfg(test)]
mod tests;
