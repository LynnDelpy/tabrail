//! input/go.rs: which keys move the keyboard to another panel, and which stay in the panel.
use super::{due, route, Dir};
use crate::input::keys::Key;
use std::time::{Duration, Instant};

fn moves(key: Key, at: usize, len: usize) -> Option<Dir> {
    route(key, at, len).err()
}

#[test]
fn left_and_right_always_move() {
    assert_eq!(moves(Key::Left, 0, 0), Some(Dir::Left));
    assert_eq!(moves(Key::Right, 3, 9), Some(Dir::Right));
}

#[test]
fn an_arrow_moves_only_past_the_first_or_last_row() {
    assert_eq!(moves(Key::ArrowUp, 0, 5), Some(Dir::Up));
    assert_eq!(moves(Key::ArrowUp, 1, 5), None);
    assert_eq!(moves(Key::ArrowDown, 4, 5), Some(Dir::Down));
    assert_eq!(moves(Key::ArrowDown, 3, 5), None);
    assert_eq!((route(Key::ArrowUp, 2, 5), route(Key::ArrowDown, 2, 5)), (Ok(Key::Up), Ok(Key::Down)), "a step is j or k");
}

#[test]
fn with_no_rows_both_arrows_are_edges() {
    assert_eq!(moves(Key::ArrowUp, 0, 0), Some(Dir::Up));
    assert_eq!(moves(Key::ArrowDown, 0, 0), Some(Dir::Down));
    assert_eq!(moves(Key::ArrowDown, 0, 1), Some(Dir::Down), "one row is both the first and the last");
}

#[test]
fn j_k_and_the_wheel_never_cross_panels() {
    for (key, at, len) in [(Key::Up, 0, 5), (Key::Down, 4, 5), (Key::Up, 0, 0), (Key::Down, 0, 0)] {
        assert_eq!(route(key, at, len), Ok(key), "stays in the panel");
    }
    assert_eq!((route(Key::Enter, 0, 0), route(Key::In, 0, 0)), (Ok(Key::Enter), Ok(Key::In)));
}

#[test]
fn a_held_arrow_asks_once_a_quarter_second_per_direction() {
    let (mut last, t0) = (None, Instant::now());
    let at = |ms: u64| t0 + Duration::from_millis(ms);
    assert!(due(&mut last, Dir::Down, at(0)), "the first goes");
    assert!(!due(&mut last, Dir::Down, at(33)) && !due(&mut last, Dir::Down, at(250)), "its repeats do not");
    assert!(due(&mut last, Dir::Up, at(260)), "another way goes at once");
    assert!(due(&mut last, Dir::Down, at(300)), "and so does the same one again after it");
    assert!(due(&mut last, Dir::Down, at(551)), "a quarter second on, the same way goes again");
}
