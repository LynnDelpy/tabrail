use super::*;
use std::sync::mpsc::channel;

/// What the decoder makes of these bytes, all of them already there.
fn decode_all(bytes: &[u8]) -> (Option<Ev>, usize) {
    let (tx, rx) = channel();
    bytes[1..].iter().for_each(|b| tx.send(*b).unwrap());
    drop(tx);
    let ev = decode(&rx, bytes[0]);
    (ev, rx.try_iter().count())
}

#[test]
fn the_hooks_keys() {
    assert_eq!(decode_all(b"\x07").0, Some(Ev::Grow));
    assert_eq!(decode_all(b"\x0e").0, Some(Ev::Shrink));
    assert_eq!(decode_all(b"\x12").0, Some(Ev::Refit));
}

#[test]
fn escape_on_its_own_and_the_arrows() {
    assert_eq!(decode_all(b"\x1b").0, Some(Ev::Esc));
    assert_eq!(decode_all(b"\x1b[A").0, Some(Ev::Up));
    assert_eq!(decode_all(b"\x1b[B").0, Some(Ev::Down));
}

#[test]
fn a_sequence_of_no_use_is_taken_out_of_the_way_whole() {
    assert_eq!(decode_all(b"\x1b[5~j"), (None, 1), "up to its ~, the j after it is a key");
    assert_eq!(decode_all(b"\x1b[1;5C").0, None);
}

#[test]
fn a_press_is_a_click_and_a_release_is_nothing() {
    assert_eq!(decode_all(b"\x1b[<0;5;3M").0, Some(Ev::Click(0, 3)));
    assert_eq!(decode_all(b"\x1b[<0;5;3m").0, None);
    assert_eq!(decode_all(b"\x1b[<2;5;3M").0, Some(Ev::Click(2, 3)));
}

#[test]
fn a_row_menus_doing() {
    assert_eq!(decode_all(b"\x183.e").0, Some(Ev::Menu(Some(3), Some('e'))));
    assert_eq!(decode_all(b"\x18.a").0, Some(Ev::Menu(None, Some('a'))));
    assert_eq!(decode_all(b"\x1812.1").0, Some(Ev::Menu(Some(12), Some('1'))));
}

#[test]
fn a_character_is_a_character_not_a_byte() {
    assert_eq!(decode_all("ö".as_bytes()).0, Some(Ev::Char('ö')));
    assert_eq!(decode_all("…".as_bytes()).0, Some(Ev::Char('…')));
    assert_eq!(decode_all(b"j").0, Some(Ev::Char('j')));
    assert_eq!(decode_all(b"\n").0, Some(Ev::Char('\n')));
}
