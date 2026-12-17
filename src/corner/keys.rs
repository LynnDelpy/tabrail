//! The keys a corner program reads from its terminal (raw, one byte at a time off a thread): what the
//! hooks poke into it (C-g grow, C-n shrink, C-r fit again), the arrows, a click, a row menu's
//! `C-x ROW . KEY`, Esc on its own, and characters. What reads the terminal reads whole sequences: one
//! it does not act on is taken out of the way, since 1 2 3, x and d are writes.
use std::sync::mpsc::Receiver;
use std::time::Duration;

#[derive(Debug, PartialEq)]
pub enum Ev {
    Grow,
    Shrink,
    Refit,
    Esc,
    Up,
    Down,
    Click(u32, usize), // button, row
    Menu(Option<usize>, Option<char>), // C-x ROW . KEY
    Char(char),
}

fn next(rx: &Receiver<u8>, ms: u64) -> Option<u8> {
    rx.recv_timeout(Duration::from_millis(ms)).ok()
}

/// A sequence of no use to us, up to the byte that ends it.
fn drain(rx: &Receiver<u8>) {
    while next(rx, 300).is_some_and(|b| !(b.is_ascii_alphabetic() || b == b'~')) {}
}

/// What is left of an SGR report (BUTTON;COLUMN;ROW then M or m): a press, as a click.
fn click(rx: &Receiver<u8>) -> Option<Ev> {
    let (mut s, mut end) = (String::new(), None);
    while let Some(b) = next(rx, 300) {
        if b.is_ascii_digit() || b == b';' { s.push(b as char) } else { end = Some(b); break }
    }
    if !matches!(end, Some(b'M' | b'm')) { drain(rx); }
    let mut f = s.split(';').map(|v| v.parse::<usize>().ok());
    let (b, _, y) = (f.next().flatten(), f.next(), f.next().flatten());
    (end == Some(b'M')).then_some(()).and(b.zip(y)).map(|(b, y)| Ev::Click(b as u32, y))
}

/// A character of UTF-8 from its first byte.
fn utf8(rx: &Receiver<u8>, b: u8) -> Option<char> {
    let n = match b { 0xf0.. => 3, 0xe0.. => 2, 0xc0.. => 1, _ => 0 };
    let mut bytes = vec![b];
    for _ in 0..n { bytes.push(next(rx, 300)?); }
    String::from_utf8(bytes).ok()?.chars().next()
}

pub fn decode(rx: &Receiver<u8>, b: u8) -> Option<Ev> {
    match b {
        0x07 => Some(Ev::Grow),
        0x0e => Some(Ev::Shrink),
        0x12 => Some(Ev::Refit),
        0x1b => match (next(rx, 50), ) {
            (None, ) => Some(Ev::Esc),
            (Some(a), ) => match (a, next(rx, 50)) {
                (b'[', Some(b'A')) => Some(Ev::Up),
                (b'[', Some(b'B')) => Some(Ev::Down),
                (b'[', Some(b'<')) => click(rx),
                (_, Some(_)) => { drain(rx); None }
                (_, None) => { drain(rx); None }
            },
        },
        0x18 => {   // C-x ROW . KEY, a row menu's doing: the dot keeps 1 2 3 out of the row
            let (mut n, mut k) = (String::new(), None);
            while let Some(c) = next(rx, 300) {
                if c.is_ascii_digit() { n.push(c as char) } else { k = Some(c); break }
            }
            if k == Some(b'.') { k = next(rx, 300); }
            Some(Ev::Menu(n.parse().ok(), k.and_then(|c| utf8(rx, c))))
        }
        _ => utf8(rx, b).map(Ev::Char),
    }
}

#[cfg(test)]
mod tests;
