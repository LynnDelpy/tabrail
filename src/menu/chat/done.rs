//! menu/chat/done.rs: the done switch, the last entry of a Claude tab's menu (look story 5): `Tell me when it is done: on` or `off`, key 0, after the gate's eight and the
//! Review entry and behind a separator. It is the chat's pane option `@notify_done` (`Seat::done`, one more field of the frame's `list-panes`): `off` reads off and anything else
//! on, and a press sets `off` or takes the option away (an absent option is on), on the chat's own pane `%N` (`Tab::chat`, as Push and Merge), then asks the sidebars to draw
//! (`sidebar-refresh`, as `tabrail-gate set` does). The hub reads the option (hub/chats/format.rs: `off` on any pane of a done chat's window silences its done note, never its
//! needs-you), nothing else does. The gate row and the review's do not matter to it, the chat menu `off` and a tab with no Claude take it away with the rest.
use crate::model::Seat;

/// Rows the entry needs: the tab's own 8 lines and the gate's 2 separators and 8 entries come to `TALL` (chat.rs), the separator and the entry are 2 more, and the Review
/// entry's line (`TALL_REVIEW`) one more where the menu has it.
pub const TALL_DONE: usize = super::TALL + 2;

/// The separator and the entry for the chat's pane, none where the id is not `%N` (a command holds ids only).
pub fn done_entry(s: &Seat) -> String {
    let id = s.pane.strip_prefix('%').filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    let Some(n) = id else { return String::new() };
    let (label, set) = if s.done == "off" { ("off", format!("set-option -pu -t '%{n}' @notify_done")) } else { ("on", format!("set-option -p -t '%{n}' @notify_done off")) };
    format!(" '' 'Tell me when it is done: {label}' 0 {{ {set} ; set-buffer -b sidebar-refresh x }}")
}
