//! input/pump.rs: the Esc key and a sequence read whole, when the bytes come in pieces and when.
use super::run;
use crate::control::Event;
use crate::input::keys::Key;
use std::sync::mpsc::channel;
use std::time::Duration;

const WAIT: u64 = 300; // the reader's wait here, and the gap that is inside it (IN) or past it (PAST)
const IN: u64 = 10;
const PAST: u64 = WAIT + 150;

/// What the reader makes of `chunks`, each sent after waiting its milliseconds, as words.
fn of(chunks: &[(&[u8], u64)]) -> Vec<&'static str> {
    let ((bytes, rx), (tx, events)) = (channel(), channel());
    let reader = std::thread::spawn(move || run(&rx, &tx, Duration::from_millis(WAIT)));
    for (chunk, wait) in chunks {
        std::thread::sleep(Duration::from_millis(*wait));
        bytes.send(chunk.to_vec()).unwrap();
    }
    std::thread::sleep(Duration::from_millis(PAST));
    drop(bytes);
    reader.join().unwrap();
    events.try_iter().map(|e| match e {
        Event::Key(Key::Esc) => "esc",
        Event::Key(Key::Down) => "down",
        Event::Key(Key::ArrowDown) => "arrow-down",
        Event::Key(Key::Up) => "up",
        Event::Key(Key::Out) => "out",
        _ => "other",
    }).collect()
}

#[test]
fn an_esc_nothing_follows_is_the_esc_key() {
    assert_eq!(of(&[(b"\x1b", 0)]), ["esc"]);
    assert_eq!(of(&[(b"\x1b", 0), (b"\x1b", PAST)]), ["esc", "esc"]);
}

#[test]
fn an_esc_that_a_sequence_goes_on_is_no_esc_key() {
    assert_eq!(of(&[(b"\x1b", 0), (b"[B", IN)]), ["arrow-down"]);
    assert_eq!(of(&[(b"\x1b[", 0), (b"O", IN), (b"j", 0)]), ["out", "down"]);
}

#[test]
fn a_sequence_that_never_finishes_is_dropped_and_what_follows_reads() {
    assert_eq!(of(&[(b"\x1b[<0;5", 0), (b"k", PAST)]), ["up"]);
    assert_eq!(of(&[(b"\x1bj", 0), (b"j", 0)]), ["down"]); // Alt+j is no key, the next j is
}
