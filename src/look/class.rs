//! The class of a Claude chat, one of five, and its mark. A pure function over what the sidebar already knows of a tab (status.rs's result, which has
//! the session record's correction in it, and the chat gate's mark `@gate_wait`): the state machine is only read, never changed.
use crate::{model::{Tab, FIELDS}, status};

pub(super) const CLAUDE: usize = 7;     // @claude, the state the hook wrote (model::FIELDS: read by number as status.rs does)
const FINISHED: usize = 10;  // @finished
const _: () = assert!(matches!(FIELDS[CLAUDE].as_bytes(), b"@claude") && matches!(FIELDS[FINISHED].as_bytes(), b"@finished"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    NeedsYou,
    Working,
    Done,
    Idle,
    Failed,
}

/// A chat finished and nobody has looked since: `@finished`, which `after-select-window` clears (tabrail.tmux). The hook (not ours to change) does not set it when
/// Claude stops: a shell command of 10 s or more that ended out of sight does, in any pane of the window, and the hub (hub/chats.rs, look story 4) where a chat's
/// `@claude` goes to done on a window not in view. A chat that finished on the tab in view reads `Idle`. The one place that decides it.
fn unseen(tab: &Tab) -> bool {
    tab.field(FINISHED) == "1"
}

/// The class of the chat in `tab` at `now`, none for a tab with no claude (a crashed Claude's leftover `@claude` is none too: `claude_any`). A refused push or
/// merge (`@gate_wait`) needs you whatever the state is. Else the state the row reads: waiting needs you, a turn in progress works (a shell or agents it left
/// running too), `done` is done while unseen, `failed` failed, the rest idle. A chat that has no state yet is idle, though its row may read the pane's own
/// `⏱`, `✗` or `✓` (status.rs `own`): the class is of the chat, so what the pane next to it does is not read, but for `@finished`, above.
pub fn of(tab: &Tab, now: i64) -> Option<Class> {
    if !tab.claude_any {
        return None;
    }
    if tab.wait.is_some() {
        return Some(Class::NeedsYou);
    }
    if tab.field(CLAUDE).is_empty() {
        return Some(Class::Idle);
    }
    Some(match status::status(tab, now).1 {
        "wait" => Class::NeedsYou,
        "busy" => Class::Working,
        "fail" => Class::Failed,
        "done" if unseen(tab) => Class::Done,
        _ => Class::Idle,
    })
}

/// The glyph and the palette key of a class's mark: `●` in the class's colour, or with `shapes` a glyph of its own (colour as well: a mark in a glyph and a colour).
pub fn mark(class: Class, shapes: bool) -> (&'static str, &'static str) {
    let (glyph, key) = match class {
        Class::NeedsYou => ("◆", "wait"),
        Class::Working => ("▶", "busy"),
        Class::Done => ("✓", "done"),
        Class::Idle => ("○", "dim"),
        Class::Failed => ("✗", "failed"),
    };
    (if shapes { glyph } else { "●" }, key)
}

#[cfg(test)]
mod tests;
