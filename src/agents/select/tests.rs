//! agents/select.rs: which rows are in view, where a click lands, and the selection staying on its tab.
use super::{is_id, is_pane, Select};
use crate::agents::rows::Entry;

fn rows(windows: &[&str]) -> Vec<Entry> {
    windows.iter().map(|w| Entry { window: w.to_string(), pane: String::new(), class: crate::look::class::Class::Idle, state: String::new(), kind: "dim", group: String::new(),
                                   topic: String::new(), note: String::new(), review: String::new() }).collect()
}

/// A selection moved to row `at` of `n` rows, `height` in view.
fn at(n: usize, height: usize, rows_at: usize) -> Select {
    let r = rows(&(0..n).map(|i| format!("@{i}")).collect::<Vec<_>>().iter().map(String::as_str).collect::<Vec<_>>());
    let mut s = Select::new(true);
    s.pick(&r, rows_at);
    s.follow(&r, height);
    s
}

#[test]
fn the_selected_row_stays_in_view_going_down_and_up() {
    let r = rows(&["@0", "@1", "@2", "@3", "@4", "@5", "@6", "@7", "@8", "@9"]);
    let mut s = Select::new(true);
    let mut seen = Vec::new();
    for to in [0, 2, 3, 4, 9, 9, 5, 4, 0] {
        s.pick(&r, to);
        s.follow(&r, 3);
        assert!(s.top <= s.at && s.at < s.top + 3, "row {to} in view: top {}", s.top);
        seen.push(s.top);
    }
    assert_eq!(seen, [0, 0, 1, 2, 7, 7, 5, 4, 0]);
}

#[test]
fn rows_that_go_pull_the_view_back_and_height_zero_is_no_view() {
    let s = at(10, 3, 9);
    assert_eq!((s.at, s.top), (9, 7));
    let (mut s, r) = (s, rows(&["@0", "@1", "@2", "@3"]));
    s.follow(&r, 3); // six rows went; the selection's tab is gone with them
    assert_eq!((s.at, s.top), (3, 1));
    s.follow(&r, 0);
    assert_eq!(s.at, 3);
}

#[test]
fn a_click_lands_on_the_row_shown_there() {
    let s = at(10, 3, 9); // top 7: lines 1 to 3 show rows 7, 8 and 9
    assert_eq!([s.row_at(1, 10), s.row_at(2, 10), s.row_at(3, 10)], [Some(7), Some(8), Some(9)]);
    assert_eq!((s.row_at(0, 10), s.row_at(4, 10)), (None, None), "above the first line, below the last row");
    assert_eq!(at(2, 5, 0).row_at(3, 2), None, "a blank line under two rows");
}

#[test]
fn the_selection_stays_on_its_tab_while_the_rows_reorder() {
    let mut s = Select::new(true);
    s.pick(&rows(&["@a", "@b", "@c"]), 1);
    let r = rows(&["@b", "@a", "@c"]);
    s.follow(&r, 5);
    assert_eq!(r[s.at].window, "@b");
}

#[test]
fn a_tab_gone_leaves_the_selection_on_its_place_and_no_rows_on_none() {
    let mut s = Select::new(true);
    s.pick(&rows(&["@a", "@b", "@c"]), 1);
    let r = rows(&["@a", "@c"]);
    s.follow(&r, 5);
    assert_eq!(r[s.at].window, "@c"); // row 1 still, now another tab: Enter acts on the row drawn
    s.follow(&rows(&["@a"]), 5);
    assert_eq!(s.at, 0); // kept in range
    s.follow(&[], 5);
    assert_eq!((s.at, s.top), (0, 0));
}

#[test]
fn only_a_window_id_goes_into_a_command() {
    assert!(is_id("@0") && is_id("@123"));
    for w in ["", "@", "12", "%3", "@1;run-shell x", "@1 -t @2", "@1\n", "@@1", " @1"] {
        assert!(!is_id(w), "{w:?}");
    }
}

#[test]
fn a_pane_id_is_a_percent_sign_and_digits() {
    assert!(is_pane("%0") && is_pane("%123"));
    for bad in ["", "%", "%1;kill-server", "%1 ", "1", "@1", "%-1", "%1\n", "%a"] {
        assert!(!is_pane(bad), "{bad:?}");
    }
}
