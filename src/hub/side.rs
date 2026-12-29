//! The hub's tmux side (hub.rs): what tmux says, on to the sidebars, and the commands of the hub's own.
use super::{chats::Chats, desktop, leave, lock, notify, out::Up, Shared};
use crate::{control::Event, settings::file::File};
use std::process::{Command, Stdio};
use std::{path::Path, sync::mpsc};

/// What tmux says: replies and notifications on to the sidebars. When its client ends, the sidebars
/// are told only if the session is gone too; a client killed or detached (`detach-client -a`) ends the
/// hub alone, so that they dial a new one instead of every pane of the server losing its sidebar.
pub fn run(rx: mpsc::Receiver<Up>, state: &Shared, sock: &Path, session: &str) {
    let mut chats = Chats::default();
    for up in rx {
        match up {
            Up::Chat(line) => {
                let Some((seen, change)) = chats.apply(&line) else { continue };
                let plan = notify::plan(&seen, &change, || notify::delivery(&File::from_env()));
                plan.cmds.iter().for_each(|cmd| lock(state).own(cmd));
                plan.desktop.iter().for_each(|body| desktop::send(body));
            }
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
