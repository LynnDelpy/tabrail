//! look story 7: a scroll marker's range, one row either side of the row it stands on, and the shapes and the one read of the file where both markers carry the mark.
use super::scroll::{at_g1, at_g3, markers, world, TREE};
use super::{chat, draw};
use crate::model::Tab;

/// g2's twelve tabs all idle but `hot`, which waits, between a tab in g1 and one in g3: list line 4 is t02, 5 is t03, 6 is t04.
fn hot(hot: usize) -> Vec<Tab> {
    let mut all = world(at_g1("idle"), at_g3("idle"));
    all[hot - 1] = chat(hot, "g2", "waiting", false);
    all
}

#[test]
fn a_marker_covers_the_row_it_stands_on_and_not_the_row_next_to_it() {
    // a window of 7 lines at the top: list lines 0 to 5 show and the ▼ stands on line 6 (t04); t03, line 5, is on screen
    for (chat, down) in [(4, true), (3, false)] {
        let m = markers(&draw(&hot(chat), TREE, &[], (26, 9), 0, false).0);
        assert_eq!((m.len(), m[0].ends_with('●')), (1, down), "t0{chat} waits: {m:?}");
    }
    // scrolled to line 4 the ▲ stands on it (t02); t03, line 5, is the first row that shows
    for (chat, up) in [(2, true), (3, false)] {
        let m = markers(&draw(&hot(chat), TREE, &[], (26, 9), 4, false).0);
        assert_eq!((m[0].starts_with(" ▲ "), m[0].ends_with('●')), (true, up), "t0{chat} waits: {m:?}");
    }
}

#[test]
fn the_shapes_and_the_one_read_of_the_file_hold_for_two_marked_markers_and_a_folded_header_out_of_view_marks_nothing_it_does_not_hide() {
    let (s, calls) = draw(&[at_g1("waiting"), at_g3("waiting")].into_iter().chain((2..=13).map(|i| chat(i, "g2", "idle", i == 13))).collect::<Vec<_>>(), TREE, &[], (26, 9), 4, true);
    let m = markers(&s);
    assert_eq!((m.len(), m.iter().all(|l| l.ends_with('◆')), calls), (2, true, 1), "▲ and ▼ both marked, shapes, one read: {m:?}");
    let (s, calls) = draw(&world(at_g1("idle"), at_g3("idle")), TREE, &["g1"], (26, 9), 99, false);
    assert_eq!((markers(&s)[0].ends_with('●'), calls), (false, 0), "a folded header above the window that hides no chat that needs the user");
}
