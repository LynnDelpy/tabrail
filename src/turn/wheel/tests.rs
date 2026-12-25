//! turn/wheel.rs: the story's matrix on a frame draw.rs builds: 20 tabs t01 … t20 in four groups of five (g1 … g4), a pane of 12
//! rows, so the list of 27 lines shows 10 of them below the header line and the offsets are 0 to 17.
use super::step;
use crate::draw::{self, view::Scroll};
use crate::frame::Frame;
use crate::{groups::read, model, timer::Timers};
use std::collections::HashSet;

fn frame(height: usize, at: usize) -> Frame {
    let tabs: Vec<_> = (1..=20).map(|i| {
        let mut f = vec![String::new(); model::FIELDS.len()];
        (f[0], f[2], f[4], f[19]) = (format!("@{i}"), format!("t{i:02}"), format!("g{}", (i - 1) / 5 + 1), "0".into());
        model::tabs(&[f.join("\t")]).remove(0)
    }).collect();
    let groups = read(&(1..=4).map(|i| format!("g{i} #4f4821 ✚\n")).collect::<String>());
    let folded = HashSet::new();
    let screen = draw::screen(&tabs, &groups, &folded, &Timers::parse(""), "", (32, height), 0, Scroll { at, follow: false });
    Frame { tabs, groups, folded, screen, size: (32, height), now: 0, timers: Timers::parse(""), held: true }
}

#[test]
fn a_notch_down_or_up_is_three_lines_and_the_frame_stands_where_it_was_sent() {
    let mut f = frame(12, 0);
    assert_eq!((step(Some(&mut f), false, 1), f.screen.view.at), (Some(3), 3));
    assert_eq!((step(Some(&mut f), false, 1), f.screen.view.at), (Some(6), 6), "a notch before the redraw counts from the first");
    assert_eq!((step(Some(&mut f), false, -1), step(Some(&mut f), false, -1)), (Some(3), Some(0)));
    assert_eq!(step(Some(&mut frame(12, 10)), false, -1), Some(7));
}

#[test]
fn a_burst_in_one_turn_is_one_move_clamped() {
    assert_eq!(step(Some(&mut frame(12, 0)), false, 5), Some(15));
    assert_eq!(step(Some(&mut frame(12, 12)), false, 5), Some(17));
    assert_eq!(step(Some(&mut frame(12, 12)), false, -9), Some(0));
    assert_eq!(step(Some(&mut frame(12, 12)), false, 0), None, "a notch each way is none");
}

#[test]
fn at_either_end_nothing_is_written() {
    for (at, notches) in [(17, 1), (17, 6), (0, -1), (500, 1)] {
        let mut f = frame(12, at);
        let end = f.screen.view.at;
        assert_eq!((step(Some(&mut f), false, notches), f.screen.view.at), (None, end), "at {at}, {notches} notches");
    }
}

#[test]
fn a_list_that_fits_ignores_the_wheel() {
    let mut f = frame(40, 0);
    assert_eq!((step(Some(&mut f), false, 1), step(Some(&mut f), false, -1)), (None, None));
}

#[test]
fn no_wheel_while_a_drag_is_on_or_before_any_frame() {
    let mut f = frame(12, 5);
    assert_eq!((step(Some(&mut f), true, 1), f.screen.view.at), (None, 5));
    assert_eq!(step(None, false, 1), None);
}
