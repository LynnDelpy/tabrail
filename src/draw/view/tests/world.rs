//! The 40 tabs in 8 groups the view's tests draw (draw/view/tests.rs), and how they read the screens.
use crate::draw::{screen, Screen};
use crate::groups::read as groups_of;
use crate::model::{tabs, Tab, FIELDS};
use crate::timer::Timers;
use std::collections::HashSet;
use std::ops::Range;

pub(in crate::draw::view) const N: usize = 55;

/// A tab as model.rs reads it: `dash` for `@dash`, `current` whether it is shown.
pub(in crate::draw::view) fn tab(id: usize, name: &str, group: &str, (dash, current): (bool, bool)) -> Tab {
    let mut f = vec![String::new(); FIELDS.len()];
    (f[0], f[2], f[3], f[4], f[6]) = (format!("@{id}"), name.into(), if current { "1" } else { "0" }.into(), group.into(), "1".into());
    (f[19], f[26]) = ("0".into(), if dash { "1" } else { "" }.into());
    tabs(&[f.join("\t")]).remove(0)
}

/// t01 … t40, five to each of g1 … g8, `current` (1-based) the shown one.
pub(in crate::draw::view) fn world(current: usize, dash: bool) -> Vec<Tab> {
    let mut all: Vec<Tab> = (1..=40).map(|i| tab(i, &format!("t{i:02}"), &format!("g{}", (i - 1) / 5 + 1), (false, i == current))).collect();
    if dash {
        all.push(tab(99, "dashboard", "", (true, current == 99)));
    }
    all
}

pub(in crate::draw::view) fn draw(all: &[Tab], folded: &[&str], height: usize, (at, follow): (usize, bool)) -> Screen {
    let groups = groups_of(&(1..=8).map(|i| format!("g{i} #4f4821 ✚\n")).collect::<String>());
    let folded: HashSet<String> = folded.iter().map(|s| s.to_string()).collect();
    screen(all, &groups, &folded, &Timers::parse(""), "", (20, height), 0, crate::draw::view::Scroll { at, follow })
}

/// `line` as it shows, escape sequences and the blanks at its end left out.
pub(in crate::draw::view) fn plain(line: &str) -> String {
    let mut esc = false;
    let out: String = line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect();
    out.trim_end().into()
}

pub(in crate::draw::view) fn text(s: &Screen) -> Vec<String> {
    s.lines.iter().map(|l| plain(l)).collect()
}

/// How many rows (not blank lines) the list has among its lines `r`.
pub(in crate::draw::view) fn count(r: Range<usize>) -> usize {
    r.filter(|&j| j % 7 != 6 && j < N).count()
}

