//! The panels' key reader (input/keys.rs) between the terminal's bytes and `parse`: what a sequence has left 50 ms on is
//! no head of one, so a lone ESC is the Esc key and the rest of a sequence that never finished is dropped.
use super::keys::{parse, Key};
use crate::control::Event;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

/// `parse` on what the chunks bring, until they end; `wait` is how long a head of a sequence waits for its tail.
pub fn run(chunks: &Receiver<Vec<u8>>, tx: &Sender<Event>, wait: Duration) {
    let mut buf = Vec::new();
    loop {
        let chunk = if buf.is_empty() { chunks.recv().ok() } else {
            match chunks.recv_timeout(wait) {
                Err(RecvTimeoutError::Timeout) => {
                    if buf == [0x1b] && tx.send(Event::Key(Key::Esc)).is_err() {
                        return;
                    }
                    buf.clear();
                    continue;
                }
                got => got.ok(),
            }
        };
        let Some(chunk) = chunk else { return };
        buf.extend_from_slice(&chunk);
        for event in parse(&mut buf) {
            if tx.send(event).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests;
