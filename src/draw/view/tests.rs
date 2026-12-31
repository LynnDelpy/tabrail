//! draw/view.rs: the matrix of story 1 on 40 tabs in 8 groups (width 20): a group is the 7 lines header, five tabs, a blank, so
//! list line j is a row unless j % 7 == 6, and the list ends at line 54. The room is height - 2 below the header line.
use super::read;
use crate::draw::Row;
use world::{count, draw, plain, text, world, N};

fn plain_world(height: usize, at: usize) -> Vec<String> {
    text(&draw(&world(0, false), &[], height, (at, false)))
}

#[test]
fn at_the_top_the_list_starts_at_its_first_line_and_a_marker_stands_on_the_last_one() {
    let (s, t) = (draw(&world(0, false), &[], 25, (0, false)), plain_world(25, 0));
    assert_eq!((t.len(), s.rows.len(), t[0].as_str()), (25, 25, ""));
    assert!(t[1].contains("g1") && t[2].contains("t01"), "{t:?}");
    assert_eq!(t[23], format!(" ▼ {} more", count(22..N)), "line 22 of the list, itself counted");
    assert!(!t.concat().contains('▲') && matches!(s.rows[24], Row::Nothing), "no ▲ at the top, the marker's row is none");
}

#[test]
fn scrolled_by_ten_the_list_starts_at_its_eleventh_line_between_two_markers() {
    let t = plain_world(25, 10);
    assert_eq!((t[1].as_str(), t[2].contains("t09")), (format!(" ▲ {} more", count(0..11)).as_str(), true), "{t:?}");
    assert_eq!(t[23], format!(" ▼ {} more", count(32..N)));
    assert!(t[24].is_empty(), "the clock is blank here");
}

#[test]
fn at_the_end_only_the_up_marker_is_left_and_the_last_row_is_above_the_clock() {
    let t = plain_world(25, 32);
    assert_eq!(t[1], format!(" ▲ {} more", count(0..33)));
    assert!(t[23].contains("t40") && !t.concat().contains('▼'), "{t:?}");
}

#[test]
fn an_offset_too_far_is_the_end_and_junk_is_nothing() {
    assert_eq!(plain_world(25, 500), plain_world(25, 32));
    assert_eq!((read("-3"), read("x"), read(""), read(" 7 "), read("1.5")), (0, 0, 0, 7, 0));
    assert_eq!(read("99999999999999999999999"), usize::MAX, "too big for a number is past the end, not the top");
    assert_eq!(plain_world(25, usize::MAX), plain_world(25, 32));
}

#[test]
fn three_lines_of_room_or_fewer_have_no_marker_and_still_show_the_offset() {
    for (height, w) in [(5, 3), (4, 2), (3, 1)] {
        for at in [0, 2, 40, 500] {
            let t = plain_world(height, at);
            let at = at.min(N - w);
            assert!(!t.concat().contains("more") && t.len() == height, "{height} {at}: {t:?}");
            assert_eq!(t[1].is_empty(), at % 7 == 6, "line {at} of the list is on top: {t:?}");
        }
    }
}

#[test]
fn a_list_whose_rows_fit_has_no_marker_and_the_offset_changes_nothing() {
    let (fit, tight) = (draw(&world(0, false), &[], 57, (0, false)), draw(&world(0, false), &[], 56, (0, false)));
    assert!(plain(&fit.lines[55]).contains("t40"), "the last row, then the clock: all of it fits");
    assert!(!text(&fit).concat().contains("more") && fit.view.moved.is_none());
    assert_eq!(text(&draw(&world(0, false), &[], 57, (30, true))), text(&fit), "an offset and a follow, nothing to scroll");
    assert!(text(&tight)[54].contains("▼ 2 more"), "one row too many: its last line is a marker");
}


mod follow;
mod marker;
mod sweep;
mod wheel;
mod world;
