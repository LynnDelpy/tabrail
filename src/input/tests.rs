//! input/keys.rs: what the agents panel's terminal sends, as the panel reads it.
use super::keys::{parse, Key};
use crate::control::Event;

/// The events as words: keys by name, a click as `click ROW` or `release ROW`, a right one as `right ROW`.
fn words(buf: &mut Vec<u8>) -> Vec<String> {
    parse(buf).iter().map(|e| match e {
        Event::Key(k) => match k { Key::Up => "up", Key::Down => "down", Key::Enter => "enter", Key::In => "in",
                                   Key::Out => "out", Key::Esc => "esc", Key::ArrowUp => "arrow-up",
                                   Key::ArrowDown => "arrow-down", Key::Left => "left", Key::Right => "right",
                                   Key::Char(c) => return format!("char {c}") }.to_string(),
        Event::Click(c) => format!("{} {}", if c.right { "right" } else if c.release { "release" } else { "click" }, c.row),
        _ => "other".into(),
    }).collect()
}

fn of(s: &str) -> Vec<String> {
    words(&mut s.as_bytes().to_vec())
}

#[test]
fn keys_and_the_focus_pair_read_whole() {
    assert_eq!(of("jk\r\n"), ["down", "up", "enter", "enter"]);
    assert_eq!(of("\x1b[A\x1b[B\x1b[C\x1b[D"), ["arrow-up", "arrow-down", "right", "left"]);
    assert_eq!(of("\x1b[I\x1b[O"), ["in", "out"]);
}

#[test]
fn a_click_is_a_report_and_a_left_press_acts() {
    assert_eq!(of("\x1b[<0;5;3M\x1b[<0;5;3m\x1b[<2;5;4M"), ["click 3", "release 3", "right 4"]);
    assert_eq!(of("\x1b[<0;5;3;9M"), Vec::<String>::new()); // not a report of three numbers
    assert_eq!(of("\x1b[<4;5;3M"), Vec::<String>::new());   // a press with ctrl, shift or meta held
}

#[test]
fn the_wheel_is_a_step_and_with_a_modifier_nothing() {
    assert_eq!(of("\x1b[<64;5;3M\x1b[<65;5;3M\x1b[<64;5;3m"), ["up", "down"]);
    assert_eq!(of("\x1b[<68;5;3M\x1b[<81;5;3M"), Vec::<String>::new());
}

#[test]
fn what_it_has_no_use_for_never_reads_as_a_key() {
    assert_eq!(of("\x1bj"), Vec::<String>::new());          // Alt+j
    assert_eq!(of("\x1b[1;5C\x1b[3~"), Vec::<String>::new()); // ctrl-right, delete: whole, not `5C` and `3~`
    assert_eq!(of("\x1b[1;3jk"), ["up"]);                    // a sequence ending in j: its own final byte
    assert_eq!(of("\x07\x7f\u{e4}"), Vec::<String>::new()); // control bytes, DEL, a letter that is more than one byte
}

#[test]
fn a_printable_ascii_key_is_a_char_and_a_sequence_never_leaks_one() {
    assert_eq!(of("ud y n"), ["char u", "char d", "char  ", "char y", "char  ", "char n"]);
    assert_eq!(of("\x1b[<0;5;3M\x1b[1;5C"), ["click 3"]); // the digits and letters inside reports are no keys
    assert_eq!(of("\x1bx"), Vec::<String>::new());        // Alt+x
}

#[test]
fn a_sequence_split_between_reads_waits_for_its_tail() {
    let mut buf = b"\x1b".to_vec();
    assert!(words(&mut buf).is_empty() && buf == b"\x1b");
    buf.extend_from_slice(b"[");
    assert!(words(&mut buf).is_empty());
    buf.extend_from_slice(b"Oj");
    assert_eq!(words(&mut buf), ["out", "down"]);
    let mut buf = b"\x1b[<0;5".to_vec();
    assert!(words(&mut buf).is_empty());
    buf.extend_from_slice(b";3M");
    assert_eq!(words(&mut buf), ["click 3"]);
    assert!(buf.is_empty());
}

/// What the sidebar's own reader makes of a report: a click `click ROW`, a wheel notch `wheel up` or `wheel down`, or nothing.
fn report(params: &str, press: bool) -> String {
    match super::report(params, press) {
        Some(Event::Click(c)) => format!("click {}", c.row),
        Some(Event::Wheel(up)) => format!("wheel {}", if up { "up" } else { "down" }),
        _ => "nothing".into(),
    }
}

#[test]
fn the_sidebars_wheel_is_its_own_event_and_never_a_click() {
    for (params, press, want) in [("64;5;3", true, "wheel up"), ("65;5;3", true, "wheel down"), ("0;5;3", true, "click 3"),
                                  ("64;5;3", false, "nothing"), ("65;5;3", false, "nothing")] { // tmux sends no release of a notch
        assert_eq!(report(params, press), want, "{params} {press}");
    }
}

#[test]
fn a_wheel_with_a_modifier_or_not_a_vertical_one_is_nothing() {
    for b in [68, 69, 72, 73, 80, 81, 84, 66, 67, 96, 128] {
        assert_eq!(report(&format!("{b};5;3"), true), "nothing", "button {b}");
    }
    for params in ["64;5;3;9", "64;5", "64", ""] {
        assert_eq!(report(params, true), "nothing", "{params:?}");
    }
}
