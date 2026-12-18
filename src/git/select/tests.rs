//! git/select.rs: the selection, Enter's URL or path, the presses, the rows in view.
use super::Select;
use crate::git::{parse::parse, rows::Row};
use crate::input::{go::Dir, keys::Key, Click};

fn rows(ids: &[&str]) -> Vec<Row> {
    parse(&ids.iter().map(|i| format!("pr\t{i}\tn\t#{i}\topen\t1\thttps://ci.example/{i}\n")).collect::<String>()).0
}

fn refs(r: &[Row]) -> Vec<&Row> {
    r.iter().collect()
}

fn press(row: usize) -> Click {
    Click { right: false, release: false, motion: false, col: 3, row, with_in: false }
}

#[test]
fn j_and_k_move_and_stop_at_the_ends() {
    let r = rows(&["a", "b", "c"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down; 4], &refs(&r));
    assert_eq!(s.at, 2);
    s.input(vec![Key::Up; 5], &refs(&r));
    assert_eq!(s.at, 0);
}

#[test]
fn enter_shows_the_url_a_move_takes_it_off_and_a_row_with_none_says_so() {
    let r = rows(&["a", "b"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down, Key::Enter], &refs(&r));
    assert_eq!(s.url.as_deref(), Some("https://ci.example/b"));
    s.input(vec![Key::Up], &refs(&r));
    assert_eq!(s.url, None);
    let none = parse("repo\tx\td\tmain\tdirty\t1\n").0;
    s.input(vec![Key::Enter], &refs(&none));
    assert_eq!(s.url.as_deref(), Some("no URL"));
    let mut s = Select::new(true);
    s.input(vec![Key::Enter, Key::Down], &[]);
    assert_eq!((s.at, s.url), (0, None));
}

#[test]
fn the_selection_stays_on_its_row_while_the_rows_reorder_and_goes_with_it() {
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
}

#[test]
fn a_press_on_a_row_selects_it_the_title_the_last_line_and_the_other_buttons_do_nothing() {
    let r = rows(&["a", "b", "c", "d"]);
    let mut s = Select::new(true);
    s.follow(&refs(&r), 3);
    s.press(&[press(3)], &refs(&r), 0);
    assert_eq!(s.at, 1, "screen line 3 is the second row: line 1 is the title");
    s.press(&[press(1), press(5), press(6)], &refs(&r), 0);
    assert_eq!(s.at, 1, "the title, a third row in view's line and the last line are none");
    s.press(&[press(4)], &refs(&r), 1);
    assert_eq!(s.at, 1, "under a back mark: line 4 is the second row's line again");
    s.press(&[Click { right: true, ..press(2) }, Click { release: true, ..press(2) }, Click { motion: true, ..press(2) }], &refs(&r), 0);
    assert_eq!(s.at, 1);
}

#[test]
fn the_arrows_ask_to_move_on_and_what_is_typed_behind_a_move_is_not_ours() {
    let r = rows(&["a", "b"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Right, Key::Down, Key::Enter, Key::Left], &refs(&r));
    assert!(s.toward.take() == Some(Dir::Right) && s.at == 0 && s.url.is_none());
    s.input(vec![Key::ArrowUp], &refs(&r));
    assert_eq!(s.toward.take(), Some(Dir::Up));
    s.input(vec![Key::Out], &refs(&r));
    assert!(!s.has);
}

#[test]
fn there_is_no_drill_in_a_second_press_and_r_c_and_l_do_nothing() {
    let r = rows(&["a", "b"]);
    let mut s = Select::new(true);
    s.follow(&refs(&r), 4);
    s.press(&[press(3), press(3)], &refs(&r), 0);
    s.input(vec![Key::Char('r'), Key::Char('c'), Key::Char('l'), Key::Char('y')], &refs(&r));
    assert_eq!((s.at, s.url.is_none()), (1, true), "the second row stays selected, no URL, nothing asked");
}
