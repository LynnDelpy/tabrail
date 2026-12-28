//! What the hub does with a chat's change (chats.rs), as tmux commands of its own and, for the desktop, a text for `notify-send` (desktop.rs). The delivery is the settings file's `notify`
//! (`off` where the line is missing or says anything else), read when a change leads to a note, never per frame. A note goes to every client that is no control client
//! (`message`: a `display-message` the hub's `run -C` makes for each, the window's name left to tmux to expand, so that a name is never part of a command's text), to the chat's window (`bell`: a BEL into its
//! pane's tty, which tmux's own `bell-action` and `monitor-bell` take from there, and which reaches the clients of that session only) or to the desktop (`desktop`). The Done mark `@finished` is written and cleared whatever the delivery says.
use super::chats::{Change, Kind, Seen, VIEW};
use crate::settings::file::File;

/// The settings file's key of the `Notify` row (settings/rows.rs, whose list a test compares with this one).
pub const KEY: &str = "notify";
#[cfg(test)]
pub const NAMES: [&str; 4] = ["off", "message", "bell", "desktop"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Off,
    Message,
    Bell,
    Desktop,
}

pub fn delivery(file: &File) -> Delivery {
    match file.get(KEY) {
        Some("message") => Delivery::Message,
        Some("bell") => Delivery::Bell,
        Some("desktop") => Delivery::Desktop,
        _ => Delivery::Off,
    }
}

/// What the hub does: tmux commands (each its own `State::own`) and a text for the desktop.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub cmds: Vec<String>,
    pub desktop: Option<String>,
}

const MESSAGE: &str = "run -C '#{L:#{?#{!:#{client_control_mode}},display-message -c \"#{client_name}\" -t WIN -d 5000 \"#{l:#{=30:window_name}}: TEXT\" ;,}}'";
const BELL: &str = "run -b -t WIN \"printf '\\\\a' 2>/dev/null > #{pane_tty}\""; // stderr first: the shell reports a tty that is gone while it opens the redirect, before a later `2>` applies
const MARK: &str = "if -F -t WIN '#{&&:#{!:VIEW},#{==:#{@claude},done}}' \"set -w -t WIN @finished 1 ; set-buffer -b sidebar-refresh x\"";
const CLEAR: &str = "if -F -t WIN '#{&&:VIEW,#{@claude}}' \"set -wu -t WIN @finished ; set-buffer -b sidebar-refresh x\"";

pub fn text(kind: Kind) -> &'static str {
    match kind {
        Kind::Needs => "needs you",
        Kind::Done => "done",
    }
}

/// A window's name for a notification: control characters gone, 30 characters at most, and the three that `notify-send` reads as markup replaced.
pub fn clean(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(30).map(|c| if "<>&".contains(c) { ' ' } else { c }).collect()
}

/// What a change leads to; `how` says the delivery, asked only for a change that has a note.
pub fn plan(seen: &Seen, change: &Change, how: impl FnOnce() -> Delivery) -> Plan {
    let win = seen.window.as_str();
    let mut plan = Plan::default();
    if change.mark {
        plan.cmds.push(MARK.replace("WIN", win).replace("VIEW", VIEW));
    }
    if change.clear {
        plan.cmds.push(CLEAR.replace("WIN", win).replace("VIEW", VIEW));
    }
    let Some(kind) = change.note else { return plan };
    match how() {
        Delivery::Off => {}
        Delivery::Message => plan.cmds.push(MESSAGE.replace("WIN", win).replace("TEXT", text(kind))),
        Delivery::Bell => plan.cmds.push(BELL.replace("WIN", win)),
        Delivery::Desktop => plan.desktop = Some(format!("{}: {}", clean(&seen.name), text(kind))),
    }
    plan
}

#[cfg(test)]
mod tests;
