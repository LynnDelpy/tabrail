//! ci/select/press.rs: right presses, a reorder since the draw, a run that is open.
use super::{held, press, refs, rows};
use crate::ci::open::Open;
use crate::input::Click;

#[test]
fn only_a_left_press_counts() {
    let r = rows(3);
    let mut s = held(&r, 5);
    let (right, release, motion) = (Click { right: true, ..press(2) }, Click { release: true, ..press(2) }, Click { motion: true, ..press(2) });
    s.press(&[right, release, motion], &refs(&r), 0);
    assert!(s.at == 0 && s.want.is_none());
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
