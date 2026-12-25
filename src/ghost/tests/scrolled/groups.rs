//! ghost/group.rs on a scrolled list: a group dragged over any row at any offset never panics, never makes a list longer than the
//! pane, and keeps its ghost where its receiving group's header is scrolled off; a tab's ghost too.
use super::{frame, H};
use crate::drag::Drag;
use crate::draw::Row;
use crate::ghost::{self, Spot};
use super::super::text;

#[test]
fn a_group_dragged_over_any_row_at_any_offset_never_panics_and_never_grows_the_list() {
    for at in 0..=12 {
        let f = frame(at);
        for from in (1..H).filter(|&r| matches!(&f.screen.rows[r], Row::Group(g, ..) if g != "Default")) {
            for (y, x) in (1..=H).flat_map(|y| (1..=14).map(move |x| (y, x))) {
                let mut d = Drag { row: from, col: 5, what: f.screen.rows[from].clone(), at: Some(y), x, spot: None };
                if let Some((lines, _)) = ghost::screen(&f, &mut d) {
                    assert_eq!(lines.len(), H, "{at}: {from} over {y},{x}");
                }
                ghost::place(&f, &mut d);
            }
        }
    }
}

#[test]
fn a_tree_cut_by_the_down_marker_keeps_the_marker_while_it_is_dragged() {
    let f = frame(0);
    let from = f.screen.rows.iter().position(|r| matches!(r, Row::Group(g, ..) if g == "Kunden")).unwrap();
    let mut d = Drag { row: from, col: 5, what: f.screen.rows[from].clone(), at: Some(5), x: 5, spot: None };
    let (lines, _) = ghost::place(&f, &mut d).unwrap();
    assert_eq!(lines.iter().filter(|l| text(l).contains('▼')).count(), 1, "{:?}", lines.iter().map(|l| text(l)).collect::<Vec<_>>());
}

#[test]
fn a_ghost_is_drawn_where_the_receiving_header_is_scrolled_off() {
    let f = frame(2); // EDK's header is above the view, e2 (@2) on row 3 under the marker on row 2
    assert!(matches!(&f.screen.rows[5], Row::Tab(id) if id == "@3") && matches!(&f.screen.rows[3], Row::Tab(id) if id == "@2"));
    let mut d = Drag { row: 5, col: 5, what: Row::Tab("@3".into()), at: None, x: 5, spot: None };
    d.to(4, 5);
    let lines = ghost::screen(&f, &mut d).expect("a ghost with no lit header").0;
    assert!(lines.len() == H && lines[3].contains("\x1b[7m"), "{:?}", lines.iter().map(|l| text(l)).collect::<Vec<_>>());
    assert_eq!(d.spot, Some(Spot::After("@2".into())));
}

#[test]
fn a_dragged_group_is_drawn_where_its_new_parents_header_is_scrolled_off() {
    let f = frame(10); // Kunden's header is far above the view, Zug's on row 6
    let zug = f.screen.rows.iter().position(|r| matches!(r, Row::Group(g, ..) if g == "Zug")).unwrap();
    let hits = (1..=H).flat_map(|y| (1..=14).map(move |x| (y, x))).filter(|&(y, x)| {
        let mut d = Drag { row: zug, col: 5, what: f.screen.rows[zug].clone(), at: Some(y), x, spot: None };
        let shown = ghost::screen(&f, &mut d);
        matches!(&d.spot, Some(Spot::Tree(Some(p), _)) if p == "Kunden") && shown.is_some_and(|(lines, _)| lines.len() == H)
    }).count();
    assert!(hits > 0, "a ghost into Kunden, whose header is not on screen");
}

#[test]
fn no_level_is_offered_on_or_beside_a_marker_where_rows_lie_hidden() {
    let f = frame(7); // ▲ on row 2, Köniz's header (depth 1) right under it on row 3, Zug on row 9
    let zug = f.screen.rows.iter().position(|r| matches!(r, Row::Group(g, ..) if g == "Zug")).unwrap();
    let home = crate::drag::group::home(&f.groups, "Zug");
    for y in [2, 3] {
        for x in [1, 3, 5, 9] {
            let mut d = Drag { row: zug, col: 5, what: f.screen.rows[zug].clone(), at: Some(y), x, spot: None };
            ghost::place(&f, &mut d);
            assert_eq!(d.spot, home, "row {y}, column {x}: no spot but where it is (the top level there would lie)");
        }
    }
    let mut d = Drag { row: zug, col: 5, what: f.screen.rows[zug].clone(), at: Some(H - 1), x: 1, spot: None };
    ghost::place(&f, &mut d);
    assert_eq!(d.spot, home, "on the ▼ row, where rows lie below");
}
