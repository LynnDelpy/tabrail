//! ci/select/press.rs: a press selects a row, a second one on it opens it, the one that gave the keyboard never does.
use super::Select;
use crate::ci::{open::Open, parse::parse, runs::Run};
use crate::input::{keys::Key, Click};
use std::time::{Duration, Instant};

fn rows(n: usize) -> Vec<Run> {
    parse(&(0..n).map(|i| format!("r{i}\tn\tb\ts\t1\trunning\thttps://ci.example/{i}\n")).collect::<String>())
}

fn press(row: usize) -> Click {
    Click { right: false, release: false, motion: false, col: 3, row }
}

/// A panel that has held the keyboard for a good while, `body` rows in view.
fn held(r: &[Run], body: usize) -> Select {
    let mut s = Select::new(true);
    let refs: Vec<&Run> = r.iter().collect();
    s.follow(&refs, body);
    s.told = Some(Instant::now() - Duration::from_secs(5));
    s
}

fn press_on(s: &mut Select, r: &[Run], clicks: &[Click], bar: usize) {
    s.press(clicks, &r.iter().collect::<Vec<_>>(), bar);
}

#[test]
fn a_press_selects_its_row_and_a_second_on_the_same_row_opens_it() {
    let r = rows(4);
    let mut s = held(&r, 5);
    press_on(&mut s, &r, &[press(3)], 0);
    assert!(s.at == 2 && s.want.is_none(), "the first press only selects");
    press_on(&mut s, &r, &[press(3)], 0);
    assert_eq!(s.want.take().map(|r| r.id), Some("r2".into()));
    press_on(&mut s, &r, &[press(1)], 0);
    assert!(s.at == 0 && s.want.is_none(), "another row: only selected");
}

#[test]
fn the_press_that_gave_the_keyboard_never_opens_whether_its_focus_in_came_before_or_after() {
    let r = rows(4);
    let mut s = Select::new(false);
    s.follow(&r.iter().collect::<Vec<_>>(), 5);
    press_on(&mut s, &r, &[press(1)], 0);
    press_on(&mut s, &r, &[press(1)], 0);
    assert!(s.want.is_none(), "the panel does not hold the keyboard yet: no press opens");
    s.input(vec![Key::In], &r.iter().collect::<Vec<_>>());
    press_on(&mut s, &r, &[press(1)], 0);
    assert!(s.want.is_none(), "its focus-in came just now: that press is the one that gave it");
    s.told = Some(Instant::now() - Duration::from_secs(1));
    press_on(&mut s, &r, &[press(1)], 0);
    assert!(s.want.is_some(), "a press a good while after: the second click");
}

#[test]
fn only_a_left_press_counts() {
    let r = rows(3);
    let mut s = held(&r, 5);
    let (right, release, motion) = (Click { right: true, ..press(2) }, Click { release: true, ..press(2) }, Click { motion: true, ..press(2) });
    press_on(&mut s, &r, &[right, release, motion], 0);
    assert!(s.at == 0 && s.want.is_none());
}

#[test]
fn a_press_outside_the_rows_does_nothing_title_empty_area_and_the_last_line() {
    let r = rows(2);
    let mut s = held(&r, 5);
    press_on(&mut s, &r, &[press(0), press(3), press(4)], 0);
    assert!(s.at == 0 && s.want.is_none(), "no row on line 3 or 4 of two rows");
    let many = rows(10);
    let mut s = held(&many, 3);
    press_on(&mut s, &many, &[press(4)], 0);
    assert_eq!(s.at, 0, "line 4 is the last line of a panel with 3 rows in view: not a row");
}

#[test]
fn the_rows_are_counted_from_the_top_of_what_is_in_view_and_below_the_back_mark() {
    let r = rows(10);
    let mut s = held(&r, 3);
    s.input(vec![Key::Down; 6], &r.iter().collect::<Vec<_>>());
    s.follow(&r.iter().collect::<Vec<_>>(), 3);
    assert_eq!((s.at, s.top), (6, 4));
    press_on(&mut s, &r, &[press(2)], 1);
    assert_eq!(s.at, 4, "screen line 2 is the first row under the back mark");
    press_on(&mut s, &r, &[press(3)], 0);
    assert_eq!(s.at, 6);
}

#[test]
fn a_press_while_a_run_is_open_does_nothing() {
    let r = rows(3);
    let mut s = held(&r, 5);
    s.open = Some(Open::new(r[0].clone(), None));
    press_on(&mut s, &r, &[press(2), press(2)], 0);
    assert!(s.at == 0 && s.want.is_none());
}
