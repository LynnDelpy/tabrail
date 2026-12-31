//! One screen of the sidebar: the group tree (groups.rs) on the terminal's own background, guides
//! connecting each subgroup to its parent two columns per level (tree.rs), a faint tint behind each
//! group's row from its fold arrow and its timer after its name (head.rs), a parent's own tabs
//! (row.rs) above its subgroups, the clock at the bottom; a long list is a window onto it (view.rs); a folded header and a scroll marker end in the needs-you mark where a chat
//! they hide needs the user (attention.rs). Colours: Catppuccin Mocha, or TABRAIL_PALETTE's.
use crate::groups::{self, Group};
use crate::model::Tab;
use crate::timer::Timers;
use crate::{head, row};
use std::collections::HashSet;

#[derive(Clone)]
pub enum Row {
    Nothing,
    Tab(String),
    // and the time's or ▷'s first and last column, and the +'s (head.rs), if shown
    Group(String, Option<(usize, usize)>, Option<usize>),
}

pub(crate) use colour::{fg, hex, parse, rgb, set};
#[cfg(test)]
pub(crate) use colour::{pick, DIM}; // the colour tests of draw/tests.rs, as they were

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
}

pub fn screen(tabs: &[Tab], groups: &[Group], folded: &HashSet<String>, timers: &Timers,
              clock: &str, size: (usize, usize), now: i64, scroll: view::Scroll) -> Screen {
    screen_with(tabs, groups, folded, timers, clock, size, now, scroll, &|| false)
}

/// `screen` with `shapes`: whether the settings file asks for the shapes of the marks (look.rs). It is called once at most and only where a folded header or a scroll
/// marker covers a chat that needs the user (attention.rs): `screen` has the dots, as a unit test reads no file.
pub fn screen_with(tabs: &[Tab], groups: &[Group], folded: &HashSet<String>, timers: &Timers, clock: &str,
                   (width, height): (usize, usize), now: i64, scroll: view::Scroll, shapes: &dyn Fn() -> bool) -> Screen {
    let marks = attention::Marks::new(tabs, groups, folded, now, shapes);
    let (mut lines, mut rows) = pin::top(tabs, width); // the header line, then the dashboard's row (pin.rs)
    let n: Vec<usize> = groups.iter().map(|g| tabs.iter().filter(|t| t.group == g.name).count()).collect();
    // a group shows while it or one below it holds a tab or has a timer: its time and menu stay in reach
    let keep: Vec<bool> = groups.iter().zip(&n).map(|(g, &n)| n > 0 || timers.running(&g.name).is_some()).collect();
    let tree = tree::walk(groups, &keep, folded);
    for tree::Shown { group: i, head, tabs: lead } in &tree {
        let group = &groups[*i];
        if group.depth == 0 && lines.len() > 1 { // one blank line after each top-level tree
            lines.push(String::new());
            rows.push(Row::Nothing);
        }
        // a folded one hides the groups below it and counts their tabs with its own
        let (fold, n) = (folded.contains(&group.name), n[*i..groups::subtree(groups, *i).end].iter().sum());
        let (line, time, plus) = head::marked(group, head, fold, n, timers.label(&group.name, now), width, marks.header(*i));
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
    let (mut lines, rows, view) = view::cut(lines, rows, tabs, (height.saturating_sub(1), width), scroll, &|r| marks.rows(r));
    lines.push(format!("{}{}\x1b[0m", fg("dim"), fit(&format!("{clock:^width$}"), width)));
    Screen { lines, rows, tree, view }
}

pub mod pin; pub mod tree; pub mod view;
mod attention;
mod colour;
mod diff;
pub use diff::changes;

#[cfg(test)]
mod tests;
