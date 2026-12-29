//! drag.rs: a click on a line of the agents block (draw/block.rs) shows that chat's tab and gives the keyboard to its Claude: the window, then the chat's pane behind it
//! (one command a reply, control mode), as the agents panel's Enter does for a tab of several panes. `Tab::chat`'s pane, which is `jump_pane`'s for those and the only Claude
//! pane of a tab of one: its window may remember the sidebar as the active pane (a click on it), and then the keyboard would stay there.
use crate::model::Tab;

/// The commands for a click on the entry of window `id`: none where no tab has that id.
pub fn go(id: &str, tabs: &[Tab]) -> Vec<String> {
    let Some(tab) = tabs.iter().find(|t| t.id == id) else { return vec![] };
    let pane = tab.chat().map_or("", |seat| seat.pane.as_str());
    let mut cmds = vec![format!("select-window -t {id}")];
    if pane.strip_prefix('%').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
        cmds.push(format!("select-pane -Z -t {pane}"));
    }
    cmds
}
