//! The sidebar's connection to tmux, as the rest of it sees it: commands, each with its own reply, and
//! what tmux pushes (tab switched, added, renamed, closed, resized, and %paste-buffer-changed from
//! `tabrail-tmux refresh`), so nothing is spawned while the sidebar runs. One tmux control connection
//! serves all the sidebars of a session (hub.rs, reached by link.rs).
mod focus;

use crate::{input::{keys::Key, Click}, link::Link};
use std::{sync::{mpsc::{channel, Receiver, RecvTimeoutError, Sender}, Arc}, thread, time::Duration};

/// The note a lost and found hub leaves in `notes`: notifications went by while it was gone.
pub const LOST: &str = "%tabrail-lost";

pub enum Event {
    Click(Click),
    Key(Key), // only the dashboard's panels read any (input/keys.rs)
    Wheel(bool), // a notch of the wheel over the sidebar, true for up (input.rs)
    Note(String), // a notification line (`%session-window-changed $1 @4`)
    Reply(Vec<String>),
    Lost(u64), // the hub was lost and dialled again: this connection's number
    Gone,
}

pub struct Tmux {
    link: Arc<Link>,
    pub rx: Receiver<Event>,
    pub tx: Sender<Event>,
    pub clicks: Vec<Click>,
    pub keys: Vec<Key>,
    pub notches: i32, // the wheel's notches that came in and are not scrolled yet, down positive (turn/wheel.rs)
    pub notes: Vec<String>,
    focus: focus::Focus, // which press gave the panel the keyboard
}

impl Tmux {
    /// Connect through the hub of `session` on the tmux server `server` (its pid), `pane` in `window`.
    pub fn attach(server: &str, session: &str, pane: &str, window: &str) -> Option<Tmux> {
        let link = Link::open(server, session, pane, window)?;
        let (tx, rx) = channel();
        let (reader, events) = (link.clone(), tx.clone());
        thread::spawn(move || reader.read(events));
        Some(Tmux { link, rx, tx, clicks: vec![], keys: vec![], notches: 0, notes: vec![], focus: Default::default() })
    }

    /// Whether this sidebar's tab is shown: a hidden one is sent only what it follows (route.rs).
    pub fn shown(&self, on: bool) {
        self.link.shown(on);
    }

    /// Send one command (one per line: each gets its own reply) and wait for its reply; clicks and
    /// notifications that come in meanwhile wait in `clicks` and `notes`. A hub lost after it was
    /// sent leaves it without one: an empty reply.
    pub fn ask(&mut self, cmd: &str) -> Vec<String> {
        let sent = self.link.send(&format!("C {cmd}"));
        loop {
            match self.rx.recv() {
                Ok(Event::Reply(lines)) => return lines,
                Ok(Event::Lost(n)) if n > sent => {
                    self.keep(Event::Lost(n));
                    return Vec::new();
                }
                event => self.keep(event.unwrap_or(Event::Gone)),
            }
        }
    }

    /// Wait for the next notification or click, at most `timeout` (None: as long as it takes); what
    /// piles up meanwhile comes along. True if something came.
    pub fn wait(&mut self, timeout: Option<Duration>) -> bool {
        let first = match timeout.map(|t| self.rx.recv_timeout(t)) {
            Some(Err(RecvTimeoutError::Timeout)) => return false,
            Some(event) => event.ok(),
            None => self.rx.recv().ok(),
        };
        let rest: Vec<Event> = self.rx.try_iter().collect();
        for event in [first.unwrap_or(Event::Gone)].into_iter().chain(rest) {
            self.keep(event);
        }
        true
    }

    fn keep(&mut self, event: Event) {
        match event {
            Event::Click(mut c) => {
                self.focus.press(&mut c, self.clicks.len());
                self.clicks.push(c);
            }
            Event::Key(k) => {
                if k == Key::In {
                    self.focus.gained(&mut self.clicks);
                }
                self.keys.push(k);
            }
            Event::Wheel(up) => self.notches += if up { -1 } else { 1 },
            Event::Note(line) => self.notes.push(line),
            Event::Lost(_) => self.notes.push(LOST.into()), // what it missed meanwhile: shown.rs asks again
            Event::Reply(_) => {}
            Event::Gone => std::process::exit(0),
        }
    }
}
