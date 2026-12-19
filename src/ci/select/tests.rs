//! ci/select.rs: the selection, the run Enter asks to open, the rows in view.
use super::Select;
use crate::ci::{parse::parse, runs::Run};
use crate::input::keys::Key;

fn rows(ids: &[&str]) -> Vec<Run> {
    parse(&ids.iter().map(|i| format!("{i}\tn\tb\ts\t1\trunning\thttps://ci.example/{i}\n")).collect::<String>())
}

fn refs(r: &[Run]) -> Vec<&Run> {
    r.iter().collect()
}

#[test]
fn j_and_k_move_and_stop_at_the_ends() {
    let r = rows(&["a", "b", "c"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down, Key::Down, Key::Down, Key::Down], &refs(&r));
    assert_eq!(s.at, 2);
    s.input(vec![Key::Up; 5], &refs(&r));
    assert_eq!(s.at, 0);
}

#[test]
fn enter_asks_for_the_selected_run_and_a_move_asks_for_nothing() {
    let r = rows(&["a", "b"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down, Key::Enter], &refs(&r));
    assert_eq!(s.want.take().map(|r| r.id), Some("b".to_string()));
    s.input(vec![Key::Up], &refs(&r));
    assert!(s.want.is_none());
}

#[test]
fn enter_without_rows_does_nothing() {
    let mut s = Select::new(true);
    s.input(vec![Key::Enter, Key::Down], &[]);
    assert_eq!((s.at, s.want.is_none()), (0, true));
}

#[test]
fn the_selection_stays_on_its_run_while_the_rows_reorder_and_goes_with_it() {
    let mut s = Select::new(true);
    let r = rows(&["a", "b", "c"]);
    s.follow(&refs(&r), 5);
    s.input(vec![Key::Down], &refs(&r));
    let r = rows(&["c", "a", "b"]);
    s.follow(&refs(&r), 5);
    assert_eq!(s.at, 2);
    let r = rows(&["c", "a"]);
    s.follow(&refs(&r), 5);
    assert_eq!(s.at, 1);
}

#[test]
fn the_selected_row_stays_in_view() {
    let r = rows(&["a", "b", "c", "d", "e"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down; 4], &refs(&r));
    s.follow(&refs(&r), 3);
    assert_eq!((s.at, s.top), (4, 2));
    s.input(vec![Key::Up; 4], &refs(&r));
    s.follow(&refs(&r), 3);
    assert_eq!((s.at, s.top), (0, 0));
}

#[test]
fn focus_in_and_out_say_whether_the_panel_holds_the_keyboard() {
    let mut s = Select::new(false);
    s.input(vec![Key::In], &[]);
    assert!(s.has);
    s.input(vec![Key::Out], &[]);
    assert!(!s.has);
}
