//! One screen of the sidebar: the group tree (groups.rs) on the terminal's own background, guides
//! connecting each subgroup to its parent two columns per level (tree.rs), a faint tint behind each
//! group's row from its fold arrow and its timer after its name (head.rs), a parent's own tabs
//! (row.rs) above its subgroups, the clock at the bottom; a long list is a window onto it (view.rs); with a Claude chat and the setting on, the agents block (block.rs) is pinned under the header. Colours: Catppuccin Mocha, or TABRAIL_PALETTE's.
use crate::groups::{self, Group};
use crate::model::Tab;
use crate::timer::Timers;
use crate::{head, row};
use std::collections::HashSet;

#[derive(Clone)]
pub enum Row {
    Nothing,
    Tab(String),
    Agent(String), // a line of the agents block (block.rs), a chat's tab by id: its note line too; a click goes to that tab (drag/agent.rs), the ghost and drop code read it as Nothing (pin::unpin)
    // and the time's or ▷'s first and last column, and the +'s (head.rs), if shown
    Group(String, Option<(usize, usize)>, Option<usize>),
}

pub(crate) const DIM: &str = "6c7086";

/// A colour's hex: Catppuccin Mocha, or `TABRAIL_PALETTE`'s (`key=hex` pairs, comma separated; the keys
/// text, current, tab, busy, pin, wait, done, dim and dark, the text on a lit header, and failed, only the failed mark's: `fail` is `wait`). Read once.
pub(crate) fn hex(key: &str) -> String {
    static SET: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    pick(SET.get_or_init(|| parse(&std::env::var("TABRAIL_PALETTE").unwrap_or_default())), key)
}

/// The colour of `key` in `set`, else Mocha's.
fn pick(set: &[(String, String)], key: &str) -> String {
    let key = match key { "text" | "current" | "tab" | "busy" | "pin" | "wait" | "done" | "dark" | "failed" => key, "fail" => "wait", _ => "dim" };
    if let Some((_, v)) = set.iter().find(|(k, _)| k == key) { return v.clone(); }
    match key {
        "text" => "cdd6f4", "current" => "b4befe", "tab" => "a6adc8", "busy" => "f9e2af", "pin" => "94e2d5",
        "wait" => "f38ba8", "done" => "a6e3a1", "dark" => "1e1e2e", "failed" => "fab387", _ => DIM,
    }.into()
}

/// The pairs of a palette setting; one that is not six hex digits is dropped.
pub(crate) fn parse(set: &str) -> Vec<(String, String)> {
    set.split(',').filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().trim_start_matches('#').to_lowercase()))
        .filter(|(_, v)| v.len() == 6 && v.chars().all(|c| c.is_ascii_hexdigit())).collect()
}

pub(crate) fn fg(key: &str) -> String {
    rgb(38, &hex(key))
}

pub(crate) fn rgb(layer: u8, hex: &str) -> String {
    let c = |i: usize| u8::from_str_radix(hex.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    format!("\x1b[{layer};2;{};{};{}m", c(0), c(2), c(4))
}

/// Cut or pad to exactly `width` characters.
pub(crate) fn fit(text: &str, width: usize) -> String {
    let cut: String = text.chars().take(width).collect();
    format!("{cut:<width$}")
}

pub struct Screen {
    pub lines: Vec<String>,
    pub rows: Vec<Row>,
    pub tree: Vec<tree::Shown>, // the groups shown and their guides, for a dragged tab's ghost (ghost.rs)
    pub view: view::View,       // where the view stands, how far it goes, where it moved to to show the current tab (view.rs)
    pub top: usize,             // the lines pinned on top (header, dashboard, agents block): rows 1..=top, never scrolled; row 0 is none of the lines'
    pub below: usize,           // the first row a dragged group's ghost may take (ghost/group.rs): pin::below's, or with a block the row under its `PROJECTS`
}

#[cfg(test)]
pub fn screen(tabs: &[Tab], groups: &[Group], folded: &HashSet<String>, timers: &Timers,
              clock: &str, size: (usize, usize), now: i64, scroll: view::Scroll) -> Screen {
    screen_with(tabs, groups, folded, timers, clock, size, now, scroll, block::Show::default()) // no agents block: the sidebar as it was
}

pub fn screen_with(tabs: &[Tab], groups: &[Group], folded: &HashSet<String>, timers: &Timers,
                   clock: &str, (width, height): (usize, usize), now: i64, scroll: view::Scroll, show: block::Show) -> Screen {
    let (mut lines, mut rows) = pin::top(tabs, width); // the header line, then the dashboard's row (pin.rs)
    let (block, block_rows) = block::lines(tabs, (width, height), now, show); // then the agents block, pinned too, up to its `PROJECTS` (block.rs)
    let blocked = !block.is_empty();
    lines.extend(block);
    rows.extend(block_rows);
    let top = lines.len();
    let (below, sep) = if blocked { (top + 1, top) } else { (pin::below(tabs), 1) }; // a ghost's first row is the first group's, under `PROJECTS`, which stands where the blank did
    let n: Vec<usize> = groups.iter().map(|g| tabs.iter().filter(|t| t.group == g.name).count()).collect();
    // a group shows while it or one below it holds a tab or has a timer: its time and menu stay in reach
    let keep: Vec<bool> = groups.iter().zip(&n).map(|(g, &n)| n > 0 || timers.running(&g.name).is_some()).collect();
    let tree = tree::walk(groups, &keep, folded);
    for tree::Shown { group: i, head, tabs: lead } in &tree {
        let group = &groups[*i];
        if group.depth == 0 && lines.len() > sep { // one blank line after each top-level tree
            lines.push(String::new());
            rows.push(Row::Nothing);
        }
        // a folded one hides the groups below it and counts their tabs with its own
        let (fold, n) = (folded.contains(&group.name), n[*i..groups::subtree(groups, *i).end].iter().sum());
        let (line, time, plus) = head::row(group, head, fold, n, timers.label(&group.name, now), width);
        lines.push(line);
        rows.push(Row::Group(group.name.clone(), time, plus));
        for tab in tabs.iter().filter(|t| !fold && t.group == group.name) {
            lines.push(row::tab(tab, lead, width, now));
            rows.push(Row::Tab(tab.id.clone()));
        }
    }
    if lines.len() > 1 {
        lines.push(String::new());
        rows.push(Row::Nothing);
    }
    let (mut lines, rows, view) = view::cut_at(lines, rows, tabs, top, (height.saturating_sub(1), width), scroll);
    lines.push(format!("{}{}\x1b[0m", fg("dim"), fit(&format!("{clock:^width$}"), width)));
    Screen { lines, rows, tree, view, top, below }
}

pub mod block; pub mod pin; pub mod tree; pub mod view;
mod diff;
pub use diff::changes;

#[cfg(test)]
mod tests;
