//! drag.rs: a move with the button held (input.rs button 32) between a press and its release only
//! follows the pointer (turn.rs calls Drag::to for that): it never stands in for the press, whose row,
//! column and row kind the release still works from, and never sets `at` or `spot`, on which the
//! release of a dragged tab forks between its drop and a plain click.
use super::{group, send, P};
use crate::drag::{left, Drag};
use crate::draw::Row;
use crate::groups::read;
use crate::input::Click;
use std::collections::HashSet;

/// `drag` after three moves away from the row it was pressed on, the rows under them another group's.
fn moved(drag: &mut Option<Drag>) -> &Drag {
    let (none, groups) = (HashSet::new(), read("Website #283147 ◆\nInfra #3b2f2a ▲\n"));
    let mut click = Click { right: false, release: false, motion: true, col: 3, row: 9, with_in: false };
    for _ in 0..3 {
        assert!(left(&click, Some(&group("Infra", false, None)), &[], &groups, &none, &P, drag).is_empty());
        click.row += 1;
    }
    drag.as_ref().expect("the press is still held")
}

#[test]
fn a_move_leaves_the_press_it_follows_alone() {
    let (mut drag, none) = (None, HashSet::new());
    let row = group("Website", false, Some("▶ 12m"));
    assert!(send(&mut drag, (12, 4), &row, false, &none).is_empty()); // the press on Website's time
    let kept = moved(&mut drag);
    assert!(matches!(&kept.what, Row::Group(g, ..) if g == "Website") && (kept.row, kept.col) == (4, 12));
    assert!(kept.at.is_none() && kept.spot.is_none() && kept.x == 12, "a move is no pointer row of its own");
    // at is None, so the release is the click it would be without them: Website folds, nothing moves
    let cmds = send(&mut drag, (2, 9), &group("Infra", false, None), true, &none);
    assert_eq!(cmds, ["set -g @sidebar_fold 'Website'", "set-buffer -b sidebar-refresh x"]);
}

#[test]
fn a_move_over_a_pressed_tab_s_row_leaves_its_click() {
    let (mut drag, none) = (None, HashSet::new());
    assert!(send(&mut drag, (5, 4), &Row::Tab("@7".into()), false, &none).is_empty()); // pressed on @7
    let kept = moved(&mut drag);
    assert!(matches!(&kept.what, Row::Tab(id) if id == "@7") && (kept.row, kept.col) == (4, 5));
    assert!(kept.at.is_none() && kept.spot.is_none(), "no ghost from the moves alone");
    // at is None, so the release is still the click it would be without them: go to the tab
    assert_eq!(send(&mut drag, (5, 12), &Row::Tab("@7".into()), true, &none), ["select-window -t @7"]);
}
