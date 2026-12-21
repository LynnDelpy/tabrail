//! The hub's tmux side (hub.rs): what tmux says, on to the sidebars, and the commands of the hub's own.
use super::{leave, lock, out::Up, Shared};
use crate::control::Event;
use std::process::{Command, Stdio};
use std::{path::Path, sync::mpsc};

/// What tmux says: replies and notifications on to the sidebars. When its client ends, the sidebars
/// are told only if the session is gone too; a client killed or detached (`detach-client -a`) ends the
/// hub alone, so that they dial a new one instead of every pane of the server losing its sidebar.
pub fn run(rx: mpsc::Receiver<Up>, state: &Shared, sock: &Path, session: &str) {
    for up in rx {
        match up {
            Up::Tmux(Event::Reply(lines)) => lock(state).reply(&lines),
            Up::Tmux(Event::Note(line)) => lock(state).note(&line),
            Up::Tmux(Event::Gone) => break,
            Up::Cmd(cmd) => lock(state).own(&cmd),
            Up::Tmux(_) => {}
        }
    }
    let alive = Command::new("tmux").args(["has-session", "-t", session]).stdout(Stdio::null()).stderr(Stdio::null())
        .status().is_ok_and(|s| s.success());
    if !alive {
        lock(state).gone();
    }
    leave(sock);
}
