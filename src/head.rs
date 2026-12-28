//! A group's header row: its guides on the sidebar's background (tree.rs), fold arrow and name (no
//! icon), its timer right after the name, then a folded group's tab count, bold on the group's tint
//! from the arrow to the row's end. At the end a dim + one column in from the edge adds a subgroup
//! (none for Default), and without a timer a dim ▷ two left of it starts one; neither for a name
//! clean() changes (it cannot travel through tmux's command strings: drag.rs folds there). The count
//! goes first (shown whole or not at all), then the name is cut; never the guides, the time, the ▷ or
//! the +.
use crate::draw::tree::{colour, Lead};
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
pub fn row(Group { name, tint, .. }: &Group, lead: &Lead, fold: bool, n: usize, time: Option<(String, &str)>,
           width: usize) -> (String, Option<(usize, usize)>, Option<usize>) {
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
    let room = width.saturating_sub(ind + len(gap) + right);
    // a cut ending in a space loses it: no double space before the time
    let head = if len(&full) > room { full.chars().take(room).collect::<String>().trim_end().into() } else { full };
    let head = head + gap;
    let count = if fold && n > 0 { format!("  {n} tab{}", if n == 1 { "" } else { "s" }) } else { String::new() };
    let room = width.saturating_sub(ind + len(&head) + right);
    let count = fit(if len(&count) <= room { &count } else { "" }, room);
    let tint = band(tint);
    let at = ind + len(&head) + len(&time) + len(&count); // the end's first column, less one
    let span = (!time.is_empty()).then(|| (ind + len(&head) + 1, ind + len(&head) + len(&time)));
    let span = span.or((!start.is_empty()).then_some((at + 2, at + 2)));
    let plus = (!end.is_empty() && plus == "+").then_some(at + len(&end) - 1);
    let (text, dim) = (fg("text"), fg("dim"));
    let lead = format!("{}{}", lead.text, " ".repeat(lead.pad));
    (format!("{lead}{tint}{text}\x1b[1m{head}{}{time}{text}{count}{dim}{end}\x1b[0m", fg(kind)), span, plus)
}

/// A header `row` drew for a group of `tint`, lit: a dragged tab would land in that group (ghost.rs).
/// Its band in its guides' colour (tree.rs), brighter than the tint, dim for a group without one; all
/// on it in `dark` (#1e1e2e in Mocha): the name, the time, the count, the ▷ and the +.
pub fn lit(line: &str, tint: &str) -> String {
    lit_in(line, tint, &fg("text"), &rgb(38, &crate::draw::hex("dark")))
}

/// `lit` with the escapes of the row's text colour and of `dark`: each further colour of the row, hex (`38;2;R;G;B`) or the terminal theme's (`38;5;N`), becomes `dark`.
fn lit_in(line: &str, tint: &str, text: &str, dark: &str) -> String {
    let start = format!("{}{text}\x1b[1m", band(tint)); // at the fold arrow, after the guides
    let Some(at) = line.find(&start) else { return line.into() };
    let mut parts = line[at + start.len()..].split("\x1b[38;"); // each further colour, up to its m
    let rest = parts.next().unwrap_or_default().to_string();
    let rest = parts.fold(rest, |r, p| r + dark + p.split_once('m').map_or("", |(_, after)| after));
    format!("{}{}{dark}\x1b[1m{rest}", &line[..at], colour(tint, 48))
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

#[cfg(test)]
mod tests;
