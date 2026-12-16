//! ci/select.rs: the selection, the URL, the rows in view.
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
fn enter_shows_the_url_and_a_move_takes_it_off() {
    let r = rows(&["a", "b"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down, Key::Enter], &refs(&r));
    assert_eq!(s.url.as_deref(), Some("https://ci.example/b"));
    s.input(vec![Key::Up], &refs(&r));
    assert_eq!(s.url, None);
}

#[test]
fn enter_without_rows_does_nothing() {
    let mut s = Select::new(true);
    s.input(vec![Key::Enter, Key::Down], &[]);
    assert_eq!((s.at, s.url), (0, None));
}

#[test]
fn the_selection_stays_on_its_run_while_the_rows_reorder_and_goes_with_it() {
    let mut s = Select::new(true);
    let r = rows(&["a", "b", "c"]);
    s.follow(&refs(&r), 5);
    s.input(vec![Key::Down, Key::Enter], &refs(&r));
    let r = rows(&["c", "a", "b"]);
    s.follow(&refs(&r), 5);
    assert_eq!((s.at, s.url.is_some()), (2, true));
    let r = rows(&["c", "a"]);
    s.follow(&refs(&r), 5);
    assert_eq!((s.at, s.url), (1, None));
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
