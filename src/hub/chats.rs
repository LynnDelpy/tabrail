//! What the hub learns of the chats (hub.rs): one tmux subscription, `tabrail-chat`, which hands over a window's value whenever it changes (a second at the soonest, and
//! every window of the session at the first look: that is the starting state, so a hub's start tells nothing). A value is `WINDOW|VIEW|CLAUDE|WAIT|QUIET|FINISHED|NAME`
//! (`FORMAT`; the name is last, as it may hold a `|`; tmux writes a value raw, so `@claude` is let through only as lowercase letters and `@finished` as `1`: a newline in an option would end the line and a `%exit` after it the hub's reader), made of what the hook and the gate wrote on the window and its panes: never of the session record's corrections
//! (status.rs), so a done with agents still running is done here. `Chats::apply` is the one place that compares a window's last value with its new one.
use std::collections::HashMap;

/// The subscription's name, as tmux sends it back.
pub const SUB: &str = "tabrail-chat";

/// In view: the window is its session's current one and a client that is no control client (the hub is one, and `session_attached` counts it) is attached to that session. In a `#{L:}` loop
/// `client_session` is the client's and `session_name` still the window's (tmux passes the loop the outer session): a `session_id` there would be the window's on both sides of a comparison.
pub const VIEW: &str = "#{&&:#{window_active},#{!=:#{L:#{?#{&&:#{!:#{client_control_mode}},#{==:#{client_session},#{session_name}}},c,}},}}";
const FORMAT: &str = "#{window_id}|VIEW|#{?#{m/r:^[a-z]*$,#{@claude}},#{@claude},?}|#{P:#{?#{m/r:^([1-9][0-9]*|merge);[^[:cntrl:]]+$,#{@gate_wait}},w,}}|#{P:#{?#{==:#{@notify_done},off},q,}}|#{?#{==:#{@finished},1},1,}|#{window_name}";

/// The command that starts the subscription of the hub's own session (a control client's subscription is for the session it is attached to).
pub fn subscribe() -> String {
    format!("refresh-client -B '{SUB}:@*:{}'", FORMAT.replace("VIEW", VIEW))
}

/// One window as the subscription says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub window: String,   // @4
    pub view: bool,
    pub claude: String,   // @claude, the hook's state: empty for a window with no chat
    pub wait: bool,       // a pane of it holds a refusal's mark (@gate_wait, as model/wait.rs reads it)
    pub quiet: bool,      // a pane of it has `@notify_done off`: no note when it is done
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
