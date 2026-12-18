//! conn/select.rs: which rows are in view, where a click lands, the selection staying on its connection and its details.
use super::{is_id, Select};
use crate::conn::rows::{Kind, Row, State};

fn rows(keys: &[&str]) -> Vec<Row> {
    keys.iter().map(|k| Row { key: k.to_string(), name: k.to_string(), kind: Kind::Tunnel, state: State::Up, port: None, start: 0,
                              pid: 0, chain: vec![], fwds: vec![], tab: None, host: None }).collect()
}

fn ten() -> Vec<Row> {
    rows(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"])
}

#[test]
fn the_selected_row_stays_in_view_going_down_and_up() {
    let (r, mut s) = (ten(), Select::new(true));
    let mut seen = Vec::new();
    for to in [0, 2, 3, 4, 9, 9, 5, 4, 0] {
        s.pick(&r, to, true);
        s.follow(&r, 3);
        assert!(s.top <= s.at && s.at < s.top + 3, "row {to} in view: top {}", s.top);
        seen.push(s.top);
    }
    assert_eq!(seen, [0, 0, 1, 2, 7, 7, 5, 4, 0]);
}

#[test]
fn the_selection_stays_on_its_connection_while_the_rows_reorder_and_the_details_go_with_it() {
    let mut s = Select::new(true);
    let r = rows(&["a", "b", "c"]);
    s.pick(&r, 1, true);
    s.detail = true;
    s.follow(&rows(&["c", "a", "b"]), 5);
    assert_eq!((s.at, s.detail), (2, true));
    s.follow(&rows(&["c", "a"]), 5);
    assert_eq!((s.at, s.detail), (1, false), "its row is gone: the row it had, no details");
}

#[test]
fn a_move_takes_a_question_and_a_message_off_the_last_row_new_rows_do_not() {
    let (r, mut s) = (ten(), Select::new(true));
    s.ctl.say("tun-a: already up");
    s.follow(&r, 5); // the first rows: its selection is new (moved), the message goes
    s.ctl.say("tun-a: already up");
    s.follow(&r, 5);
    assert!(s.ctl.line().is_some(), "the same selection on new rows: they stay");
    s.pick(&r, 1, true);
    assert!(s.ctl.line().is_none(), "a move clears them");
}

#[test]
fn a_move_takes_the_details_off_the_last_row() {
    let (r, mut s) = (ten(), Select::new(true));
    s.detail = true;
    s.pick(&r, 1, true);
    assert!(!s.detail);
    s.detail = true;
    s.follow(&r, 5);
    assert!(s.detail, "new rows with the same selection keep them");
}

#[test]
fn a_click_lands_on_the_row_shown_there() {
    let (r, mut s) = (ten(), Select::new(true));
    s.pick(&r, 9, true);
    s.follow(&r, 3); // top 7: lines 1 to 3 show rows 7, 8 and 9
    assert_eq!([s.row_at(1, 10), s.row_at(2, 10), s.row_at(3, 10)], [Some(7), Some(8), Some(9)]);
    assert_eq!((s.row_at(0, 10), s.row_at(4, 10)), (None, None), "above the first line, below the last row");
    s.pick(&r, 0, true);
    s.follow(&r, 3); // top 0 of 10 rows: line 4 is the count or the details, not row 3
    assert_eq!([s.row_at(3, 10), s.row_at(4, 10), s.row_at(5, 10)], [Some(2), None, None]);
}

#[test]
fn no_rows_is_no_selection_and_only_a_window_id_goes_to_tmux() {
    let mut s = Select::new(true);
    s.follow(&[], 3);
    assert_eq!((s.at, s.top), (0, 0));
    assert!(is_id("@12") && !is_id("@") && !is_id("3") && !is_id("@1; kill-server") && !is_id(""));
}
