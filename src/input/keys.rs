//! The agents panel's keys (agents.rs), read whole from its terminal: `j` and `k` or the arrows move, Enter
//! acts, and the focus-in and focus-out of tabrail-dash.tmux (ESC [ I, ESC [ O) say whether the panel holds
//! the keyboard. A mouse report in the same stream is a click (`click`), a left press acts; the wheel is a step.
//! Anything else, an Alt+key (ESC and one byte) or a longer sequence, is dropped as a whole: its tail never
//! reads as a key, as the `3` of `;3M` would.
use super::click;
use crate::control::Event;
use std::io::Read;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub enum Key {
    Up,
    Down,
    Enter,
    In,  // the panel gained the keyboard
    Out, // and lost it
}

/// What a finished CSI sequence (ESC [, `params`, its last byte) means.
fn csi(params: &[u8], last: u8) -> Option<Event> {
    match (params, last) {
        (b"", b'I') => Some(Event::Key(Key::In)),
        (b"", b'O') => Some(Event::Key(Key::Out)),
        (b"", b'A') => Some(Event::Key(Key::Up)),
        (b"", b'B') => Some(Event::Key(Key::Down)),
        // the wheel, which tmux sends to a pane that asked for the mouse: a step up or down
        ([b'<', b'6', b'4', b';', ..], b'M') => Some(Event::Key(Key::Up)),
        ([b'<', b'6', b'5', b';', ..], b'M') => Some(Event::Key(Key::Down)),
        ([b'<', rest @ ..], b'M' | b'm') => click(std::str::from_utf8(rest).ok()?, last == b'M').map(Event::Click),
        _ => None,
    }
}

/// The events `buf` holds, what they used drained; the start of a sequence not finished stays.
pub fn parse(buf: &mut Vec<u8>) -> Vec<Event> {
    let (mut out, mut i) = (Vec::new(), 0);
    while i < buf.len() {
        match buf[i] {
            b'j' => out.push(Event::Key(Key::Down)),
            b'k' => out.push(Event::Key(Key::Up)),
            b'\n' | b'\r' => out.push(Event::Key(Key::Enter)),
            0x1b => {
                let Some(&next) = buf.get(i + 1) else { break };
                if next != b'[' {
                    i += 2; // Alt and a key
                    continue;
                }
                let Some(len) = buf[i + 2..].iter().position(|b| (0x40..=0x7e).contains(b)) else { break };
                out.extend(csi(&buf[i + 2..i + 2 + len], buf[i + 2 + len]));
                i += len + 2;
            }
            _ => {}
        }
        i += 1;
    }
    buf.drain(..i);
    out
}

/// Keys and clicks from the terminal until it closes, as events.
pub fn read(tx: Sender<Event>) {
    let (mut buf, mut chunk, mut last) = (Vec::new(), [0u8; 256], Instant::now());
    while let Ok(n @ 1..) = std::io::stdin().read(&mut chunk) {
        // what a read left unfinished is a lone Esc, not the head of a sequence, once 50 ms have gone by
        if last.elapsed() > Duration::from_millis(50) {
            buf.clear();
        }
        buf.extend_from_slice(&chunk[..n]);
        for event in parse(&mut buf) {
            if tx.send(event).is_err() {
                return;
            }
        }
        last = Instant::now();
    }
}
