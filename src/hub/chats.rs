//! What the hub learns of the chats (hub.rs): one tmux subscription, `tabrail-chat`, which hands over a window's value whenever it changes (a second at the soonest, and
//! every window of the session at the first look: that is the starting state, so a hub's start tells nothing). A chat's value is `WINDOW|VIEW|CLAUDE|WAIT|QUIET|FINISHED|NAME`,
//! a window with no `@claude` is `WINDOW|0|||||` (`format.rs`: the name is last, as it may hold a `|`; CLAUDE is `waiting`, `done` or `x` for any other state, as no option's text but the name's
//! is sent), made of what the hook and the gate wrote on the window and its panes: never of the session record's corrections (status.rs), so a done with agents still running is done here. A window
//! with no `@claude` is no chat to the hub: a mark on its pane is no note, though the sidebar still draws it (the state hook that sets `@claude` runs on every tool call, so only a Claude without that hook is meant). `Chats::apply` is the one place that compares a window's last value with its new one.
use std::collections::HashMap;

/// The subscription's name, as tmux sends it back.
pub const SUB: &str = "tabrail-chat";

mod format;
pub use format::{subscribe, VIEW};

/// One window as the subscription says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub window: String,   // @4
    pub view: bool,
    pub claude: String,   // waiting, done or x (the hook's other states); empty for a window with no chat
    pub wait: bool,       // a pane of it holds a refusal's mark (@gate_wait, as model/wait.rs reads it)
    pub quiet: bool,      // a pane of it has `@notify_done off` (asked only of a chat that is done): no note when it is done
    pub finished: bool,   // @finished
    pub name: String,     // window_name, raw
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Needs,
    Done,
}

/// What a new value of a window leads to: a note to tell (before the delivery and the done switch's `quiet`, which the settings decide), `@finished` to write, `@finished` to clear.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub note: Option<Kind>,
    pub mark: bool,
    pub clear: bool,
}

/// `%subscription-changed tabrail-chat $0 @1 1 - : VALUE` as a window, none for another line or one that is not whole.
pub fn parse(line: &str) -> Option<Seen> {
    let (_, value) = line.strip_prefix("%subscription-changed ")?.strip_prefix(SUB)?.split_once(" : ")?;
    let f: Vec<&str> = value.splitn(7, '|').collect();
    let id = f.first()?.strip_prefix('@').filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))?;
    let [_, view, claude, wait, quiet, finished, name] = f[..] else { return None };
    Some(Seen { window: format!("@{id}"), view: view == "1", claude: claude.into(), wait: !wait.is_empty(), quiet: !quiet.is_empty(), finished: finished == "1", name: name.into() })
}

fn needs(s: &Seen) -> bool {
    s.wait || s.claude == "waiting"
}

/// What the window's new value leads to, `old` the value before (none: the first sighting, the starting state). Nothing for the window in view: its change is seen. A chat's
/// done is marked (`@finished`, which the sidebars read as Done) unless one is there; a note is a change into needs you (waiting, or a refusal's mark, and not
/// already) or into done (not already, nothing that needs you, the done switch not off). `@finished` of a chat window in view is cleared: `after-select-window` clears it for
/// `select-window` alone. A window with no chat (`@claude` empty) keeps its own `@finished`: the shell hook's.
pub fn change(old: Option<&Seen>, new: &Seen) -> Change {
    let clear = new.view && new.finished && !new.claude.is_empty();
    let Some(old) = old.filter(|_| !new.view) else { return Change { clear, ..Change::default() } };
    let done = new.claude == "done" && old.claude != "done";
    let note = if needs(new) && !needs(old) {
        Some(Kind::Needs)
    } else if done && !needs(new) && !new.quiet {
        Some(Kind::Done)
    } else {
        None
    };
    Change { note, mark: done && !new.finished, clear }
}

const LIMIT: usize = 4096; // windows kept: tmux says nothing when one closes, so past this the table starts again (the next change of a window is then its first sighting, none)

#[derive(Default)]
pub struct Chats {
    seen: HashMap<String, Seen>, // by window id, which a server never uses twice
}

impl Chats {
    /// A subscription line: the window's new value and what it leads to, none for any other line.
    pub fn apply(&mut self, line: &str) -> Option<(Seen, Change)> {
        let new = parse(line)?;
        if self.seen.len() >= LIMIT {
            self.seen.clear();
        }
        let change = change(self.seen.get(&new.window), &new);
        self.seen.insert(new.window.clone(), new.clone());
        Some((new, change))
    }
}

#[cfg(test)]
mod tests;
