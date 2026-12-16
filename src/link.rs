//! The sidebar's line to tmux: one connection to its session's hub (hub.rs), instead of a control
//! client of its own. Lost (the hub was killed), it dials again and starts a hub if none answers
//! (dial.rs), says who it is anew and tells its caller (`Event::Lost`), so that a command that went
//! to the dead hub is not waited for.
mod dial;

use crate::control::Event;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::Sender;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex, MutexGuard};
use std::{path::PathBuf, process, thread, time::Duration};

pub struct Link {
    sock: PathBuf,
    session: String,
    hello: String,       // H PANE WINDOW
    shown: AtomicBool,   // what the hub was told last
    out: Mutex<(UnixStream, u64)>, // the line, and which one (the number of connections so far)
}

impl Link {
    pub fn open(server: &str, session: &str, pane: &str, window: &str) -> Option<Arc<Link>> {
        let sock = dial::sock(server, session)?;
        let out = dial::dial(&sock, session, 5)?;
        let hello = format!("H {pane} {window}");
        let link = Link { sock, session: session.into(), hello, shown: AtomicBool::new(true), out: Mutex::new((out, 0)) };
        link.send(&link.hello);
        Some(Arc::new(link))
    }

    fn line(&self) -> MutexGuard<'_, (UnixStream, u64)> {
        self.out.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// One line to the hub; which connection it went over.
    pub fn send(&self, text: &str) -> u64 {
        let line = self.line();
        let _ = writeln!(&line.0, "{text}").and_then(|_| (&line.0).flush());
        line.1
    }

    /// The hub takes every notification of this sidebar, or only the few a hidden one needs.
    pub fn shown(&self, on: bool) {
        if self.shown.swap(on, Ordering::Relaxed) != on {
            self.send(if on { "S 1" } else { "S 0" });
        }
    }

    /// What the hub says, as events, until tmux is gone. A lost hub is dialled again after a pause
    /// that differs per sidebar, so that they do not all start one at once.
    pub fn read(&self, events: Sender<Event>) {
        loop {
            let stream = self.line().0.try_clone();
            if stream.is_ok_and(|s| dial::pump(s, &events)) {
                break;
            }
            thread::sleep(Duration::from_millis(u64::from(process::id() % 40) * 10));
            let Some(stream) = dial::dial(&self.sock, &self.session, 3) else {
                if dial::tmux_alive() {
                    continue;
                }
                break;
            };
            let n = {
                let mut line = self.line();
                *line = (stream, line.1 + 1);
                line.1
            };
            self.send(&self.hello);
            self.send(if self.shown.load(Ordering::Relaxed) { "S 1" } else { "S 0" });
            if events.send(Event::Lost(n)).is_err() {
                return;
            }
        }
        let _ = events.send(Event::Gone);
    }
}
