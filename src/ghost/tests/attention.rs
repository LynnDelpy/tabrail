//! look story 7 against the click and drag code (drag.rs, ghost.rs): the needs-you mark is part of a folded header's line and no row of its own, so a click reads
//! the header's columns as without it (the mark's own column folds, as the count's does) and a tab dragged across the header lights it with the mark dark.
use super::{drag, P};
use crate::draw::{self, fg, view::Scroll, Row};
use crate::{drag::{left, Drag}, frame::Frame, ghost::screen, groups::read, input::Click, model, timer::Timers};

/// Kunden folded over `a` (in `state`) and `b`, Zug with `z` to drag, width 32: every tab a chat.
fn world(state: &str) -> Frame {
    let tabs: Vec<_> = [("a", "Kunden", state), ("b", "Kunden", "idle"), ("z", "Zug", "idle")].iter().enumerate().map(|(i, (name, group, state))| {
        let mut f = vec![String::new(); model::FIELDS.len()];
        (f[0], f[2], f[4], f[6], f[7], f[15], f[17], f[19]) = (format!("@{}", i + 1), name.to_string(), group.to_string(), "1".into(), state.to_string(), format!("%{}", i + 1), "claude".into(), "0".into());
        model::tabs(&[f.join("\t")]).remove(0)
    }).collect();
    let (groups, folded) = (read("Kunden #4f4821 ✚\nZug #3a344e ✚\n"), ["Kunden".to_string()].into());
    let screen = draw::screen_with(&tabs, &groups, &folded, &Timers::parse(""), "", (32, 30), 1000, Scroll::default(), &|| false);
    Frame { tabs, groups, folded, screen, size: (32, 30), now: 1000, timers: Timers::parse(""), held: true }
}

/// The row of Kunden's header, and what a press and a release at column `col` of it send.
fn header(f: &Frame) -> usize {
    f.screen.rows.iter().position(|r| matches!(r, Row::Group(n, ..) if n == "Kunden")).unwrap()
}

fn click(f: &Frame, col: usize) -> Vec<String> {
    let (mut d, row) = (None, header(f));
    let mut sent = Vec::new();
    for release in [false, true] {
        let click = Click { right: false, release, motion: false, col, row, with_in: false };
        sent = left(&click, f.screen.rows.get(row), &f.tabs, &f.groups, &f.folded, &P, &mut d);
    }
    sent
}

fn plain(line: &str) -> String {
    let mut esc = false;
    line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect()
}

#[test]
fn a_click_on_a_marked_header_sends_what_one_on_the_unmarked_header_sends_at_every_column() {
    let (marked, plain_world) = (world("waiting"), world("idle"));
    let at = plain(&marked.screen.lines[header(&marked) - 1]).chars().position(|c| c == '●').expect("the mark is drawn") + 1;
    assert_ne!(marked.screen.lines[header(&marked) - 1], plain_world.screen.lines[header(&plain_world) - 1]);
    let sent: Vec<Vec<String>> = (1..=32).map(|col| click(&marked, col)).collect();
    assert_eq!(sent, (1..=32).map(|col| click(&plain_world, col)).collect::<Vec<_>>());
    let kinds: std::collections::HashSet<_> = sent.iter().collect();
    assert_eq!(kinds.len(), 3, "the fold, the ▷'s timer and the + : {kinds:?}");
    assert_eq!(sent[at - 1], ["set -g @sidebar_fold ''", "set-buffer -b sidebar-refresh x"], "the mark's own column folds, the open group unfolded");
}

#[test]
fn a_tab_dragged_over_a_marked_header_lights_it_as_the_unmarked_one_and_goes_where_it_goes() {
    let (marked, plain_world) = (world("waiting"), world("idle"));
    let (a, b) = (drag(&marked, "@3", &[header(&marked) + 1]), drag(&plain_world, "@3", &[header(&plain_world) + 1]));
    let (lit, same) = (&a.0[header(&marked) - 1], &b.0[header(&plain_world) - 1]);
    assert!(plain(lit).contains('●') && !lit.contains(&fg("wait")) && lit != &marked.screen.lines[header(&marked) - 1], "lit: the mark dark with the rest: {lit:?}");
    assert_eq!(plain(lit).replace('●', " "), plain(same), "the same header text");
    assert_eq!((&a.0[..header(&marked) - 1], &a.0[header(&marked)..], &a.1), (&b.0[..header(&marked) - 1], &b.0[header(&marked)..], &b.1), "every other line and the release");
}

#[test]
fn a_folded_marked_group_dragged_off_its_row_takes_its_mark_with_it_and_its_ghost_has_none() {
    let ghost = |f: &Frame| {
        let from = header(f);
        let mut d = Drag { row: from, col: 5, what: f.screen.rows[from].clone(), at: None, x: 5, spot: None };
        let y = f.screen.rows.iter().rposition(|r| !matches!(r, Row::Nothing)).unwrap() + 1; // the blank under the last tab
        d.to(y, 0);
        screen(f, &mut d).expect("the ghost is drawn at the foot of the list").0
    };
    let (marked, plain_world) = (world("waiting"), world("idle"));
    assert!(marked.screen.lines.iter().any(|l| plain(l).contains('●')), "the frame has the mark before the drag");
    let lines = ghost(&marked);
    assert!(lines.iter().all(|l| !plain(l).contains('●')), "{:?}", lines.iter().map(|l| plain(l)).collect::<Vec<_>>());
    assert_eq!(lines, ghost(&plain_world), "the ghost screen is the same bytes with or without the mark");
}
