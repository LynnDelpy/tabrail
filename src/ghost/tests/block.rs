//! The agents block (draw/block.rs) against the drag code: its lines are no tab to pick up and no place to drop, a tab let go over them stays where it was, and a group
//! dragged to the top finds the places it found without them, its ghost under `PROJECTS`.
use super::{frame, text, P};
use crate::drag::{left, Drag};
use crate::draw::{self, block::Show, view::Scroll, Row};
use crate::frame::Frame;
use crate::ghost::{gone, screen, Spot};
use crate::{input::Click, model::Wait};

/// The frame of TABS with the chats of @3 and @7 marked by a refused push each: the block on, 7 lines: header, AGENTS, two entries with a note, PROJECTS.
fn blocked() -> Frame {
    let mut f = frame(&[]);
    for t in f.tabs.iter_mut().filter(|t| t.id == "@3" || t.id == "@7") {
        (t.claude_any, t.wait) = (true, Some(Wait::Push(2)));
    }
    f.screen = draw::screen_with(&f.tabs, &f.groups, &f.folded, &f.timers, "", f.size, 0, Scroll::default(), Show { on: true, shapes: false });
    f
}

/// Press on row `from` holding `what`, moved over `path`, let go on the last: the commands the release sends.
fn drag(f: &Frame, what: Row, from: usize, path: &[usize]) -> Vec<String> {
    let mut d = Some(Drag { row: from, col: 5, what, at: None, x: 5, spot: None });
    for &y in path {
        d.as_mut().unwrap().to(y, 5);
        let _ = screen(f, d.as_mut().unwrap());
    }
    let up = *path.last().unwrap_or(&from);
    crate::ghost::place(f, d.as_mut().unwrap());
    let click = Click { right: false, release: true, motion: false, col: 5, row: up, with_in: false };
    left(&click, f.screen.rows.get(up), &f.tabs, &f.groups, &f.folded, &P, &mut d)
}

fn tab_row(f: &Frame, id: &str) -> usize {
    f.screen.rows.iter().position(|r| matches!(r, Row::Tab(t) if t == id)).unwrap()
}

#[test]
fn the_block_is_pinned_rows_of_its_chats_and_the_first_group_follows_projects() {
    let f = blocked();
    let kinds: Vec<String> = f.screen.rows[..9].iter().map(|r| match r { Row::Agent(id) => id.clone(), Row::Group(..) => "g".into(), _ => "-".into() }).collect();
    assert_eq!((kinds, f.screen.top, f.screen.below, text(&f.screen.lines[6]).as_str()), (["-", "-", "-", "@3", "@3", "@7", "@7", "-", "g"].map(String::from).to_vec(), 7, 8, " PROJECTS"));
}

#[test]
fn an_entry_shows_no_ghost_and_its_drag_never_ends_early() {
    let f = blocked();
    let mut d = Drag { row: 3, col: 5, what: Row::Agent("@3".into()), at: None, x: 5, spot: None };
    d.to(20, 5);
    assert!(screen(&f, &mut d).is_none() && !gone(&f, &d));
    assert!(gone(&f, &Drag { row: 3, col: 5, what: Row::Agent("@99".into()), at: None, x: 5, spot: None }), "a line no longer drawn ends the drag");
}

#[test]
fn a_tab_let_go_over_the_block_stays_where_it_was_and_elsewhere_lands_as_it_did_without() {
    let (f, plain) = (blocked(), frame(&[]));
    for row in 1..8 {
        assert!(drag(&f, Row::Tab("@8".into()), tab_row(&f, "@8"), &[row]).is_empty(), "row {row}");
    }
    let (a, b) = (drag(&f, Row::Tab("@8".into()), tab_row(&f, "@8"), &[tab_row(&f, "@5") + 1]), drag(&plain, Row::Tab("@8".into()), tab_row(&plain, "@8"), &[tab_row(&plain, "@5") + 1]));
    assert!(!a.is_empty() && a == b, "{a:?} {b:?}");
}

#[test]
fn a_group_dragged_to_the_top_puts_its_ghost_under_projects_and_let_go_over_an_entry_moves_nothing() {
    let f = blocked();
    let (first, last) = (8, f.screen.rows.iter().rposition(|r| matches!(r, Row::Group(g, ..) if g != "Default")).unwrap());
    let Row::Group(first_name, ..) = f.screen.rows[first].clone() else { panic!() };
    for row in [1, 2, 7, 8] { // the header, the heading, PROJECTS and the first group: the top of the list
        let mut d = Drag { row: last, col: 5, what: f.screen.rows[last].clone(), at: None, x: 5, spot: None };
        d.to(row, 1);
        let (lines, _) = screen(&f, &mut d).unwrap();
        assert_eq!(d.spot, Some(Spot::Tree(None, Some(first_name.clone()))), "row {row}");
        assert_eq!((text(&lines[6]).as_str(), lines[7].contains("\x1b[7m")), (" PROJECTS", true), "row {row}: the ghost is the line under PROJECTS");
    }
    for row in 3..7 {
        let mut d = Drag { row: last, col: 5, what: f.screen.rows[last].clone(), at: None, x: 5, spot: None };
        d.to(row, 1);
        assert!(screen(&f, &mut d).is_none(), "no ghost over an entry's line {row}");
        assert!(drag(&f, f.screen.rows[last].clone(), last, &[row]).is_empty(), "let go on an entry's line {row}");
        let tab = tab_row(&f, "@8");
        assert!(drag(&f, Row::Tab("@8".into()), tab, &[tab - 2, row]).is_empty(), "a tab that was over a spot and is let go on an entry's line {row}: nothing");
    }
    assert!(!drag(&f, f.screen.rows[last].clone(), last, &[8]).is_empty(), "let go on the first group's row, as before: it goes first");
}
