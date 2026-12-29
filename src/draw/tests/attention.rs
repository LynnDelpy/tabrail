//! draw.rs `screen_with`, look story 7: a folded group's header ends in the needs-you mark when a chat it hides needs the user, the matrix of the story
//! (scrolled: scroll.rs), and what the settings file is asked: never where nothing is folded and nothing scrolled, once at most otherwise.
use crate::{draw::{fg, screen_with, tree::Lead, view::Scroll, Row, Screen}, groups::read, head, model::{tabs, Tab, FIELDS}, timer::Timers};
use std::cell::Cell;

mod cost;
mod groups;
mod range;
mod scroll;

const TREE: &str = "g1 #4f4821 ✚\ng2 #2a383b ✚\n";
const NEST: &str = "g1 #4f4821 ✚\n  sub #5e3f53 ✚\ng2 #2a383b ✚\n";

/// Window INDEX in GROUP running claude in STATE (`@claude`; `push`: idle, with a refused push marked on its pane, `@gate_wait`), `current` the shown tab.
fn chat(index: usize, group: &str, state: &str, current: bool) -> Tab {
    let mut f = vec![String::new(); FIELDS.len()];
    let (state, wait, finished) = match state { "push" => ("idle", "2;r", ""), "unseen" => ("done", "", "1"), s => (s, "", "") };
    for (i, v) in [(0, format!("@{index}")), (1, index.to_string()), (2, format!("t{index:02}")), (3, u8::from(current).to_string()), (4, group.into()), (6, "1".into()),
                   (7, state.into()), (10, finished.into()), (15, format!("%{index}")), (17, "claude".into()), (19, "0".into()), (31, wait.into())] {
        f[i] = v;
    }
    tabs(&[f.join("\t")]).remove(0)
}

/// The screen at `size` from line `at` with `folded` groups, and how often the settings file was asked for its shapes (`shapes` the answer).
fn draw(all: &[Tab], tree: &str, folded: &[&str], size: (usize, usize), at: usize, shapes: bool) -> (Screen, usize) {
    let (calls, folded) = (Cell::new(0), folded.iter().map(|s| s.to_string()).collect());
    let s = screen_with(all, &read(tree), &folded, &Timers::parse(""), "", size, 1000, Scroll { at, follow: false }, &|| { calls.set(calls.get() + 1); shapes });
    (s, calls.get())
}

fn plain(line: &str) -> String {
    let mut esc = false;
    let out: String = line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect();
    out.trim_end().into()
}

/// The same rows: what a click, a drag and a menu read (a mark is part of the line and adds none).
fn same(a: &Screen, b: &Screen) -> bool {
    a.rows.len() == b.rows.len() && a.rows.iter().zip(&b.rows).all(|rows| match rows {
        (Row::Nothing, Row::Nothing) => true,
        (Row::Tab(x), Row::Tab(y)) => x == y,
        (Row::Group(n, t, p), Row::Group(m, u, q)) => (n, t, p) == (m, u, q),
        _ => false,
    })
}

#[test]
fn a_folded_group_whose_hidden_chat_needs_the_user_ends_its_header_in_the_mark_and_only_that_changes() {
    let gone = |state: &str| [chat(1, "g1", state, false), chat(2, "g1", "idle", false), chat(3, "g2", "idle", true)];
    let (before, none) = draw(&gone("idle"), TREE, &["g1"], (26, 12), 0, false);
    assert_eq!(none, 0, "no chat needs the user: no mark, no file");
    for state in ["waiting", "push"] {
        let (s, calls) = draw(&gone(state), TREE, &["g1"], (26, 12), 0, false);
        assert_eq!(plain(&s.lines[1]).replace('●', " ").trim_end(), plain(&before.lines[1]), "{state}: the glyph in the count's padding, the line otherwise as it was");
        assert!(s.lines[1].contains(&format!("{} ●", fg("wait"))) && calls == 1, "{state}: the wait colour, the file read once: {:?}", s.lines[1]);
        assert!(same(&s, &before) && s.lines[2..] == before.lines[2..], "{state}: no row added, no other line touched");
    }
    let g1 = &read(TREE)[0];
    assert_eq!(before.lines[1], head::row(g1, &Lead::default(), true, 2, None, 26).0, "a header with no hidden chat that needs the user is head.rs's, byte for byte");
}

#[test]
fn only_a_chat_that_needs_the_user_marks_and_never_the_shown_tabs_or_an_open_groups() {
    let (open, calls) = draw(&[chat(1, "g1", "waiting", false), chat(2, "g2", "idle", true)], TREE, &[], (26, 12), 0, false);
    assert_eq!((calls, plain(&open.lines[1]).contains('●')), (0, false), "unfolded: its row shows it");
    assert_eq!(crate::look::class::of(&chat(1, "g1", "unseen", false), 1000), Some(crate::look::class::Class::Done), "the fixture is a done chat that waits to be seen");
    for state in ["writing", "thinking", "done", "unseen", "idle", "failed", ""] {
        let (s, calls) = draw(&[chat(1, "g1", state, false), chat(2, "g2", "idle", true)], TREE, &["g1"], (26, 12), 0, false);
        assert_eq!((calls, plain(&s.lines[1]).contains('●')), (0, false), "state {state:?}");
    }
    let (s, calls) = draw(&[chat(1, "g1", "waiting", true), chat(2, "g1", "idle", false)], TREE, &["g1"], (26, 12), 0, false);
    assert_eq!((calls, plain(&s.lines[1]).contains('●')), (0, false), "the shown tab's chat is in front of the user");
}

#[test]
fn a_parent_folded_over_a_subgroup_counts_its_tabs_and_a_folded_subgroup_marks_its_own_header() {
    let all = [chat(1, "sub", "waiting", false), chat(2, "g2", "idle", true)];
    let header = |s: &Screen, name: &str| s.lines[s.rows.iter().position(|r| matches!(r, Row::Group(n, ..) if n == name)).unwrap() - 1].clone();
    let (s, _) = draw(&all, NEST, &["g1"], (26, 12), 0, false);
    assert!(plain(&header(&s, "g1")).contains('●') && !plain(&header(&s, "g2")).contains('●'), "{:?}", s.lines);
    let (s, _) = draw(&all, NEST, &["sub"], (26, 12), 0, false);
    assert!(!plain(&header(&s, "g1")).contains('●') && plain(&header(&s, "sub")).contains('●'), "the open parent shows the subgroup's header, which has it: {:?}", s.lines);
}
