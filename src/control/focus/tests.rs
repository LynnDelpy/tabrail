//! control/focus.rs: which press gave the panel the keyboard, whichever of the two came in first.
use super::Focus;
use crate::input::Click;

fn press() -> Click {
    Click { right: false, release: false, motion: false, col: 3, row: 2, with_in: false }
}

#[test]
fn a_press_right_after_the_focus_in_is_the_one_that_gave_the_keyboard_and_the_next_is_not() {
    let (mut f, mut clicks) = (Focus::default(), vec![]);
    f.gained(&mut clicks);
    let mut first = press();
    f.press(&mut first, 0);
    let mut second = press();
    f.press(&mut second, 1);
    assert!(first.with_in && !second.with_in, "a fast second click is a second click");
}

#[test]
fn a_focus_in_right_after_a_press_still_waiting_marks_that_press() {
    let (mut f, mut clicks) = (Focus::default(), vec![press()]);
    let mut first = press();
    f.press(&mut first, 0);
    clicks[0] = first;
    f.gained(&mut clicks);
    assert!(clicks[0].with_in);
    let mut next = press();
    f.press(&mut next, 1);
    assert!(!next.with_in, "and the press after it is not marked: the focus-in found its press");
}

#[test]
fn a_focus_in_with_no_press_near_marks_nothing_and_a_late_press_is_a_press_like_another() {
    let (mut f, mut clicks) = (Focus::default(), vec![]);
    f.gained(&mut clicks);
    f.gained = f.gained.and_then(|t| t.checked_sub(std::time::Duration::from_secs(5)));
    let mut late = press();
    f.press(&mut late, 0);
    assert!(!late.with_in, "the keyboard came by Alt+e, the press is seconds later");
}

#[test]
fn right_presses_releases_and_moves_neither_take_the_mark_nor_give_it() {
    let (mut f, mut clicks) = (Focus::default(), vec![]);
    f.gained(&mut clicks);
    for mut c in [Click { right: true, ..press() }, Click { release: true, ..press() }, Click { motion: true, ..press() }] {
        f.press(&mut c, 0);
        assert!(!c.with_in);
    }
    let mut left = press();
    f.press(&mut left, 1);
    assert!(left.with_in, "the left press after them still is the one");
}
