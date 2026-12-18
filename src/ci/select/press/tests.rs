//! ci/select/press.rs: a press selects a row, a second one on it opens it, the one that gave the keyboard never does.
use super::Select;

mod more;
use crate::ci::{parse::parse, runs::Run};
use crate::input::{keys::Key, Click};

pub(super) fn rows(n: usize) -> Vec<Run> {
    parse(&(0..n).map(|i| format!("r{i}\tn\tb\ts\t1\trunning\thttps://ci.example/{i}\n")).collect::<String>())
}

pub(super) fn press(row: usize) -> Click {
    Click { right: false, release: false, motion: false, col: 3, row, with_in: false }
}

fn first(row: usize) -> Click {
    Click { with_in: true, ..press(row) }
}

pub(super) fn refs(r: &[Run]) -> Vec<&Run> {
    r.iter().collect()
}

/// A panel that holds the keyboard, `body` rows in view.
pub(super) fn held(r: &[Run], body: usize) -> Select {
    let mut s = Select::new(true);
    s.follow(&refs(r), body);
    s
}

#[test]
fn a_press_selects_its_row_and_a_second_on_the_same_row_opens_it() {
    let r = rows(4);
    let mut s = held(&r, 5);
    s.press(&[press(3)], &refs(&r), 0);
    assert!(s.at == 2 && s.want.is_none(), "the first press only selects");
    s.press(&[press(3)], &refs(&r), 0);
    assert_eq!(s.want.take().map(|r| r.id), Some("r2".into()));
    s.press(&[press(1)], &refs(&r), 0);
    assert!(s.at == 0 && s.want.is_none(), "another row: only selected");
}

#[test]
fn a_row_the_keys_selected_opens_on_its_first_press_the_mark_is_on_it() {
    let r = rows(4);
    let mut s = held(&r, 5);
    s.input(vec![Key::Down], &refs(&r));
    s.press(&[press(2)], &refs(&r), 0);
    assert_eq!(s.want.take().map(|r| r.id), Some("r1".into()));
}

#[test]
fn the_press_that_gave_the_keyboard_never_opens_a_fast_second_one_does() {
    let r = rows(4);
    let mut s = Select::new(false);
    s.follow(&refs(&r), 5);
    s.press(&[press(1)], &refs(&r), 0);
    s.press(&[press(1)], &refs(&r), 0);
    assert!(s.want.is_none(), "the panel does not hold the keyboard yet: no press opens");
    s.input(vec![Key::In], &refs(&r));
    s.press(&[first(1)], &refs(&r), 0);
    assert!(s.want.is_none(), "it came with the focus-in: that press is the one that gave the keyboard");
    s.press(&[press(1)], &refs(&r), 0);
    assert!(s.want.is_some(), "the press behind it, as fast as it came: the second click");
}

#[test]
fn a_press_outside_the_rows_does_nothing_title_empty_area_and_the_last_line() {
    let r = rows(2);
    let mut s = held(&r, 5);
    s.press(&[press(0), press(3), press(4)], &refs(&r), 0);
    assert!(s.at == 0 && s.want.is_none(), "no row on line 3 or 4 of two rows");
    let many = rows(10);
    let mut s = held(&many, 3);
    s.press(&[press(4)], &refs(&many), 0);
    assert_eq!(s.at, 0, "line 4 is the last line of a panel with 3 rows in view: not a row");
}

#[test]
fn the_rows_are_counted_from_the_top_of_what_is_in_view_and_below_the_back_mark() {
    let r = rows(10);
    let mut s = held(&r, 3);
    s.input(vec![Key::Down; 6], &refs(&r));
    s.follow(&refs(&r), 3);
    assert_eq!((s.at, s.top), (6, 4));
    s.press(&[press(2)], &refs(&r), 1);
    assert_eq!(s.at, 4, "screen line 2 is the first row under the back mark");
    s.press(&[press(3)], &refs(&r), 0);
    assert_eq!(s.at, 6);
}
