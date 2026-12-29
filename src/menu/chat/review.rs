//! menu/chat/review.rs: the Review entry of a marked chat's menu (spec chat-gate, story 6), after the gate's eight (chat.rs): `Review (N)` for a push's mark, `Review` for a merge's,
//! key 9 as in Alt+r's chooser, run as `tabrail-gate review PANE CLIENT` (tabrail-gate-review), which reads the mark itself and parses it as strictly as model/wait.rs.
use super::{clean, Lazygit};
use crate::{model::{Tab, Wait}, settings::file::File};
use std::time::Instant;

pub const TALL_REVIEW: usize = super::TALL + 1; // the entry's line

/// What a Claude tab's menu gets after its own items: the gate's eight entries, the Review entry where the tab has a mark and the review is on (empty for none) and the done switch.
pub struct Chat {
    pub gate: String,
    pub review: String,
    pub done: String,
}

/// Whether a marked tab's menu gets the entry: some tab is marked, the file says neither `review off` nor `menu off` (which has no entry at all) and lazygit is on PATH. The ask for
/// lazygit comes last and only while a tab is marked (lazygit.rs keeps the answer a minute), so an unmarked menu, and one that is off, costs nothing.
pub fn review_on(tabs: &[Tab], file: &File, lazygit: &mut Lazygit, now: Instant) -> bool {
    tabs.iter().any(|t| t.wait.is_some()) && file.get("review") != Some("off") && file.get("menu") != Some("off") && lazygit.on(now)
}

/// The entry for a tab with a mark, after the eight: `Review (2)`, `Review` for a merge's. The client is the menu's own (`#{client_name}`: a mouse binding runs it).
pub fn review_entry(wait: Option<&Wait>, pane: &str) -> String {
    let label = match wait { Some(Wait::Push(n)) => format!("Review ({n})"), Some(Wait::Merge) => "Review".into(), None => return String::new() };
    format!(" '{label}' 9 {{ run-shell -b \"#{{@tabrail_dir}}/tabrail-gate review '{}' '#{{client_name}}'\" }}", clean(pane))
}
