//! draw/view/wheel.rs: the offset a wheel's notches lead to, from the view `cut` reports, on the 55-line list of the other tests: a
//! pane of height 25 shows 23 of them (the header line and the clock are not the list's), so 0 to 32 are the offsets there are.
use super::world::{draw, text, world};
use crate::draw::view::View;

fn view(height: usize, at: usize) -> View {
    draw(&world(0, false), &[], height, (at, false)).view
}

#[test]
fn a_notch_is_three_lines_down_or_up() {
    assert_eq!((view(25, 0).step(1), view(25, 10).step(1), view(25, 10).step(-1)), (Some(3), Some(13), Some(7)));
}

#[test]
fn a_burst_is_one_move_clamped_to_the_ends() {
    assert_eq!((view(25, 0).step(5), view(25, 30).step(5), view(25, 5).step(-9)), (Some(15), Some(32), Some(0)));
    assert_eq!((view(25, 10).step(0), view(25, 10).step(i32::MAX), view(25, 10).step(i32::MIN)), (None, Some(32), Some(0)));
}

#[test]
fn nothing_where_the_view_already_stands() {
    assert_eq!((view(25, 32).step(1), view(25, 32).step(7), view(25, 0).step(-1), view(25, 0).step(-4)), (None, None, None, None));
}

#[test]
fn the_end_is_the_clamped_offset_never_the_options_text() {
    let v = view(25, 500);
    assert_eq!((v.at, v.max, v.step(1), v.step(-1)), (32, 32, None, Some(29)), "500 is the end: a notch down writes nothing");
}

#[test]
fn a_list_that_fits_has_nothing_to_scroll() {
    let all: Vec<String> = (1..=8).map(|i| format!("g{i}")).collect();
    let folded = draw(&world(0, false), &all.iter().map(String::as_str).collect::<Vec<_>>(), 25, (500, false)).view;
    for v in [view(60, 0), view(60, 500), folded, view(1, 0)] {
        assert_eq!((v.at, v.max, v.step(1), v.step(-1)), (0, 0, None, None));
    }
}

#[test]
fn the_view_says_where_the_follow_put_it() {
    let v = draw(&world(40, false), &[], 25, (0, true)).view;
    assert_eq!((v.moved, v.at, v.max), (Some(32), 32, 32));
    assert_eq!(draw(&world(1, false), &[], 25, (7, true)).view.moved, Some(0), "t01 and its header are above the view at 7");
}

#[test]
fn a_window_too_small_for_markers_scrolls_by_notches_too() {
    let v = view(3, 0); // the header line, one list line, the clock
    assert_eq!((v.max, v.step(1), v.step(-1)), (54, Some(3), None));
}

#[test]
fn a_pinned_dashboard_row_takes_a_line_of_the_window_and_the_end_is_still_the_last_tab() {
    let v = draw(&world(0, true), &[], 25, (500, false)).view;
    assert_eq!((v.at, v.max), (v.max, view(25, 0).max + 2), "a line less to show the list in, and the blank under the dashboard's row is a line of it");
    assert_eq!((v.step(1), v.step(-1)), (None, Some(v.max - 3)));
    let t = text(&draw(&world(0, true), &[], 25, (v.max, false)));
    assert!(t[1].contains("dashboard") && t[23].contains("t40"), "the dashboard's row stays, the last tab ends the list: {t:?}");
}
