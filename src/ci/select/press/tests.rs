//! ci/select/press.rs: a press selects a row, a second one on it opens it, the one that gave the keyboard never does.
use super::Select;
use crate::ci::{open::Open, parse::parse, runs::Run};
use crate::input::{keys::Key, Click};

fn rows(n: usize) -> Vec<Run> {
    parse(&(0..n).map(|i| format!("r{i}\tn\tb\ts\t1\trunning\thttps://ci.example/{i}\n")).collect::<String>())
}

fn press(row: usize) -> Click {
    Click { right: false, release: false, motion: false, col: 3, row, with_in: false }
}

fn first(row: usize) -> Click {
    Click { with_in: true, ..press(row) }
}

fn refs(r: &[Run]) -> Vec<&Run> {
    r.iter().collect()
}

/// A panel that holds the keyboard, `body` rows in view.
fn held(r: &[Run], body: usize) -> Select {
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
fn only_a_left_press_counts() {
    let r = rows(3);
    let mut s = held(&r, 5);
    let (right, release, motion) = (Click { right: true, ..press(2) }, Click { release: true, ..press(2) }, Click { motion: true, ..press(2) });
    s.press(&[right, release, motion], &refs(&r), 0);
    assert!(s.at == 0 && s.want.is_none());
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

#[test]
fn a_press_is_on_the_run_that_was_there_when_the_list_was_drawn() {
    let r = rows(3);
    let mut s = held(&r, 5);
    let now = vec![r[2].clone(), r[0].clone(), r[1].clone()]; // reordered since the draw
    s.press(&[press(2)], &refs(&now), 0);
    assert_eq!((s.at, s.want.is_none()), (2, true), "the second row drawn was r1, now the third: selected, not opened");
    s.press(&[press(2)], &refs(&now), 0);
    assert_eq!(s.want.take().map(|r| r.id), Some("r1".into()), "and a second press opens r1");
    let gone = vec![r[2].clone()];
    s.press(&[press(1)], &refs(&gone), 0);
    assert!(s.want.is_none(), "a run that left the list since is nothing to select");
}

#[test]
fn a_press_while_a_run_is_open_does_nothing() {
    let r = rows(3);
    let mut s = held(&r, 5);
    s.open = Some(Open::new(r[0].clone(), None));
    s.press(&[press(2), press(2)], &refs(&r), 0);
    assert!(s.at == 0 && s.want.is_none());
}
