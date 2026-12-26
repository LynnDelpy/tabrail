//! `tabrail --settings`: the page of the chat gate's features and tabrail's commands, in a popup (`tabrail-settings`, Alt+i and the empty-space
//! menu's Settings…). It is a process of its own, no sidebar and no hub: it reads the settings file (file.rs), the machine (env.rs) and the
//! `@tabrail_*` options once when it opens, draws its rows (rows.rs, page.rs) and writes the file on a key. Up and Down or `j` and `k` move
//! over the rows, Enter or Space switches a feature or cycles a value, `q` and Esc leave. Nothing here edits settings.json or a git config.
mod env;
mod file;
mod page;
mod rows;

use crate::{control::Event, input::keys};
use std::{io::Write, process::{Command, Stdio}, sync::mpsc::channel, thread};

pub struct Page {
    file: file::File,
    env: env::Env,
    at: usize,               // the selected row
    failed: Option<String>,  // why the last write failed, shown on the row it was for
}

impl Page {
    /// A key: true when it leaves the page.
    fn key(&mut self, key: keys::Key) -> bool {
        use keys::Key::*;
        self.failed = None;
        match key {
            Up | ArrowUp => self.at = self.at.saturating_sub(1),
            Down | ArrowDown => self.at = (self.at + 1).min(rows::ROWS.len() - 1),
            Enter | Char(' ') => self.switch(),
            Esc | Char('q') => return true,
            _ => {}
        }
        false
    }

    /// Enter on the selected row: its other state or next value, none where it needs something.
    fn switch(&mut self) {
        let row = &rows::ROWS[self.at];
        if !rows::missing(row, &self.env).is_empty() {
            return;
        }
        if let Err(why) = self.file.set(row.key, rows::next(row, rows::value(&self.file, row))) {
            self.failed = Some(why.to_string());
        }
    }
}

/// The popup's rows and columns.
fn size() -> (usize, usize) {
    let out = Command::new("stty").arg("size").stdin(Stdio::inherit()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    let n: Vec<usize> = out.unwrap_or_default().split_whitespace().filter_map(|s| s.parse().ok()).collect();
    if n.len() == 2 && n[0] > 0 && n[1] > 0 { (n[0], n[1]) } else { (24, 80) }
}

pub fn run() {
    let (xdg, home) = (std::env::var("XDG_CONFIG_HOME").ok(), std::env::var("HOME").ok());
    let mut page = Page { file: file::File::load(file::path(xdg.as_deref(), home.as_deref())), env: env::Env::read(), at: 0, failed: None };
    let _ = Command::new("stty").args(["-icanon", "-echo", "-isig", "-ixon", "icrnl"]).stdin(Stdio::inherit()).status();
    let (tx, keys) = channel();
    thread::spawn(move || keys::read(tx));
    let (mut out, (height, width)) = (std::io::stdout(), size());
    let _ = write!(out, "\x1b[?1049h").and_then(|_| out.flush()); // the alternate screen, as the panels have: run from a shell the page leaves its screen as it was
    loop {
        let mut lines = page::lines(&page, width.saturating_sub(1));
        lines.truncate(height);
        let _ = write!(out, "\x1b[?25l\x1b[H\x1b[2J{}", lines.join("\r\n")).and_then(|_| out.flush());
        match keys.recv() {
            Ok(Event::Key(key)) if page.key(key) => break,
            Err(_) => break,
            Ok(_) => {}
        }
    }
    let _ = write!(out, "\x1b[?25h\x1b[?1049l").and_then(|_| out.flush());
    let _ = Command::new("stty").arg("sane").stdin(Stdio::inherit()).status(); // run from a shell: its echo and its keys back
}

#[cfg(test)]
mod tests;
