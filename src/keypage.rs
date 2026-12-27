//! `tabrail --keys FILE`: the keys page, in a popup (`tabrail-keys-page`, the menu's `?`, `?` in the key tables sidenav and panes): the rows of the list
//! `tabrail-keys.list` (FILE) under their groups (lines.rs), scrolled by `j` and `k`, the arrows or the wheel, Space and `b` a page, `g` and `G` the ends,
//! `q` and Esc leave. A process of its own, no sidebar, no hub and no tmux call: it reads the file once and draws what the terminal's size lets it, and
//! nothing wraps (a line is cut at the width). The screen and the terminal's modes (`stty -g` as they were) are put back on every way out: a key, input that
//! ends (a client that went), a panic (`Screen` drops); not a signal.
mod lines;

use crate::{control::Event, input::keys::{self, Key}};
use std::{io::Write, process::{Command, Stdio}, sync::mpsc::channel, thread};

/// The new top line after `key`, None for a key that leaves; `room` rows show of `len` lines.
fn step(top: usize, key: Key, room: usize, len: usize) -> Option<usize> {
    let last = len.saturating_sub(room);
    Some(match key {
        Key::Up | Key::ArrowUp => top.saturating_sub(1),
        Key::Down | Key::ArrowDown => (top + 1).min(last),
        Key::Char(' ') => (top + room).min(last),
        Key::Char('b') => top.saturating_sub(room),
        Key::Char('g') => 0,
        Key::Char('G') => last,
        Key::Esc | Key::Char('q') => return None,
        _ => top,
    })
}

/// The whole screen, `height` lines: the title, `room` lines of `body` from `top` (blank ones after the end), the footer.
fn screen(body: &[String], top: usize, (height, width): (usize, usize)) -> String {
    let room = height.saturating_sub(2);
    let fit = |s: String| s.chars().take(width.saturating_sub(1)).collect::<String>();
    let mut out = vec![fit(format!(" tabrail keys   {}-{} of {}", (top + 1).min(body.len()), (top + room).min(body.len()), body.len()))];
    out.extend(body.iter().skip(top).take(room).cloned());
    out.resize(height.saturating_sub(1).max(1), String::new());
    out.push(fit(" q Esc close   j k wheel scroll   Space b page   g G ends".into()));
    out.join("\r\n")
}

/// The terminal while the page is up: its modes as they were, saved, and put back on drop.
struct Screen {
    saved: Option<String>,
}

impl Screen {
    fn enter(out: &mut impl Write) -> Screen {
        let saved = Command::new("stty").arg("-g").stdin(Stdio::inherit()).output().ok().and_then(|o| String::from_utf8(o.stdout).ok());
        let _ = Command::new("stty").args(["-icanon", "-echo", "-isig", "-ixon", "icrnl"]).stdin(Stdio::inherit()).status();
        let _ = write!(out, "\x1b[?1049h\x1b[?1000h\x1b[?1006h\x1b[?25l").and_then(|_| out.flush());
        Screen { saved: saved.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let mut out = std::io::stdout();
        let _ = write!(out, "\x1b[?25h\x1b[?1000l\x1b[?1006l\x1b[?1049l").and_then(|_| out.flush());
        let mut stty = Command::new("stty");
        let _ = stty.arg(self.saved.as_deref().unwrap_or("sane")).stdin(Stdio::inherit()).status();
    }
}

/// The page's body at the terminal's `width` (its last column is left alone): the groups, or the one line that says why there are none.
fn page(rows: &[lines::Row], (path, read): (&str, bool), width: usize) -> Vec<String> {
    match rows.is_empty() {
        true => lines::none(path, read, width.saturating_sub(1)),
        false => lines::body(rows, width.saturating_sub(1)),
    }
}

pub fn run() {
    let path = std::env::args().nth(2).unwrap_or_default();
    let read = std::fs::read_to_string(&path);
    let text = read.as_deref().unwrap_or_default();
    let rows = lines::parse(text);
    let (tx, input) = channel();
    thread::spawn(move || keys::read(tx));
    let (mut out, mut top) = (std::io::BufWriter::with_capacity(1 << 16, std::io::stdout()), 0); // a frame is one write: a screen is never seen half drawn
    let _screen = Screen::enter(&mut out);
    loop {
        let size = crate::settings::size();
        let body = page(&rows, (&path, read.is_ok()), size.1);
        let room = size.0.saturating_sub(2);
        top = top.min(body.len().saturating_sub(room));
        let _ = write!(out, "\x1b[H\x1b[2J{}", screen(&body, top, size)).and_then(|_| out.flush());
        match input.recv() {
            Ok(Event::Key(key)) => match step(top, key, room, body.len()) {
                Some(at) => top = at,
                None => break,
            },
            Err(_) => break,
            Ok(_) => {}
        }
    }
}

#[cfg(test)]
mod tests;
