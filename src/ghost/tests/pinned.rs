//! The pinned dashboard row (draw/pin.rs) against the drag code: a drag from it moves nothing and shows no ghost, a tab let go on
//! it or on the blank row under it lands where its ghost last stood, and a group dragged to the top finds the places it found
//! without it, its ghost never above the row.
use super::{drag, frame, text};
use crate::draw::{self, Row};
use crate::drag::Drag;
use crate::frame::Frame;
use crate::ghost::{screen, Spot};
use crate::model::{self, FIELDS};

/// The frame of TABS with the session's dashboard as @11: its row second, a blank one under it, then the first group.
fn pinned() -> Frame {
    let mut f = frame(&[]);
    let mut raw = vec![String::new(); FIELDS.len()];
    (raw[0], raw[2], raw[4], raw[19], raw[26]) = ("@11".into(), "dashboard".into(), "Default".into(), "0".into(), "1".into());
    f.tabs.push(model::tabs(&[raw.join("\t")]).remove(0));
    f.screen = draw::screen(&f.tabs, &f.groups, &f.folded, &f.timers, "", f.size, 0, crate::draw::view::Scroll::default());
    f
}

#[test]
fn the_row_is_second_above_every_group_and_none_of_them() {
    let f = pinned();
    assert_eq!([text(&f.screen.lines[0]), text(&f.screen.lines[1]), text(&f.screen.lines[2])], ["", " ▦ dashboard", ""]);
    assert!(matches!(&f.screen.rows[2], Row::Tab(id) if id == "@11"));
    assert!(matches!(&f.screen.rows[4], Row::Group(..)), "the first group follows the blank row");
    assert_eq!(f.screen.rows.iter().filter(|r| matches!(r, Row::Tab(id) if id == "@11")).count(), 1, "one row, not repeated in Default");
}

#[test]
fn a_drag_from_the_row_shows_no_ghost_and_sends_nothing() {
    let f = pinned();
    for path in [vec![7], vec![3, 9], vec![4]] {
        let (lines, sent) = drag(&f, "@11", &path);
        assert!(lines == f.screen.lines && sent.is_empty(), "path {path:?}: {sent:?}");
    }
}

#[test]
fn a_press_and_release_on_the_row_goes_to_the_dashboard() {
    assert_eq!(drag(&pinned(), "@11", &[]).1, ["select-window -t @11"]);
}

#[test]
fn a_tab_let_go_on_the_row_or_the_blank_one_under_it_stays_where_it_was() {
    let f = pinned();
    for row in [2, 3] {
        let (_, sent) = drag(&f, "@8", &[row]); // the last of the tabs
        assert!(sent.is_empty(), "row {row}: {sent:?}");
    }
}

#[test]
fn a_tab_taken_over_a_spot_and_let_go_on_the_row_lands_on_that_spot_as_over_any_blank_row() {
    let f = pinned();
    let (_, there) = drag(&f, "@8", &[15, 12]);
    assert!(!there.is_empty());
    for row in [2, 3] {
        assert_eq!(drag(&f, "@8", &[15, 12, row]).1, there, "row {row}");
    }
}

/// The first and the last group the screen draws but Default, which never moves.
fn ends(f: &Frame) -> (String, String) {
    let names: Vec<String> = f.screen.rows.iter().filter_map(|r| match r { Row::Group(g, ..) if g != "Default" => Some(g.clone()), _ => None }).collect();
    (names[0].clone(), names[names.len() - 1].clone())
}

#[test]
fn a_group_dragged_to_the_top_goes_before_the_first_group_from_the_header_line_the_row_or_under_it_and_its_ghost_stays_below_the_row() {
    let (f, (first, last)) = (pinned(), ends(&pinned()));
    for row in [1, 2, 3] {
        let from = f.screen.rows.iter().position(|r| matches!(r, Row::Group(g, ..) if *g == last)).unwrap();
        let mut d = Drag { row: from, col: 5, what: f.screen.rows[from].clone(), at: None, x: 5, spot: None };
        d.to(row, 1);
        let (lines, _) = screen(&f, &mut d).unwrap();
        assert_eq!(d.spot, Some(Spot::Tree(None, Some(first.clone()))), "row {row}");
        assert_eq!(text(&lines[1]), " ▦ dashboard", "row {row}: the ghost is not above it");
        assert!(lines[2].contains("\x1b[7m"), "row {row}: the ghost is the next line");
    }
}
