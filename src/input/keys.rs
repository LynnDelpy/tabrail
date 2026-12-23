//! The dashboard panels' keys (agents.rs, ci.rs, git.rs, conn.rs, backup.rs), read whole from their terminal: `j` and `k` or the up and down
//! arrows step, and Enter acts. The arrows are keys of their own, `ArrowUp` and `ArrowDown`, `Left` and `Right`: they take
//! the keyboard on to the next panel (go.rs) where `j`, `k` and the wheel, `Up` and `Down`, stay in the panel. Esc gives a
//! grown page back, and the focus-in and focus-out of tabrail-dash.tmux (ESC [ I, ESC [ O) say whether the panel holds the
//! keyboard. A mouse report in the same stream is a click (`click`), a left press acts; the wheel is a step. Any other
//! printable ASCII key is a `Char` (conn.rs: `u`, `d` and the answer to a prompt, where any other key cancels). Anything
//! else, an Alt+key (ESC and one byte) or a longer sequence, is dropped as a whole: its tail never reads as a key, as the `3`
//! of `;3M` would. An ESC that nothing follows within 50 ms is the Esc key.
use super::click;
use crate::control::Event;
use std::io::Read;
use std::sync::mpsc::{channel, Sender};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Up,        // `k` and the wheel
    Down,      // `j` and the wheel
    ArrowUp,
    ArrowDown,
    Left,
    Right,
    Enter,
    Esc,
    Char(char), // any other printable ASCII key
    In,  // the panel gained the keyboard
    Out, // and lost it
}

/// What a finished CSI sequence (ESC [, `params`, its last byte) means.
fn csi(params: &[u8], last: u8) -> Option<Event> {
    match (params, last) {
        (b"", b'I') => Some(Event::Key(Key::In)),
        (b"", b'O') => Some(Event::Key(Key::Out)),
        (b"", b'A') => Some(Event::Key(Key::ArrowUp)),
        (b"", b'B') => Some(Event::Key(Key::ArrowDown)),
        (b"", b'C') => Some(Event::Key(Key::Right)),
        (b"", b'D') => Some(Event::Key(Key::Left)),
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
            b @ 0x20..=0x7e => out.push(Event::Key(Key::Char(b as char))),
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
    let (bytes, chunks) = channel();
    std::thread::spawn(move || {
        let mut chunk = [0u8; 256];
        while let Ok(n @ 1..) = std::io::stdin().read(&mut chunk) {
            if bytes.send(chunk[..n].to_vec()).is_err() {
                return;
            }
        }
    });
    super::pump::run(&chunks, &tx, std::time::Duration::from_millis(50));
}
