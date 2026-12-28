//! menu/chat.rs: a line of the agents block (draw/block.rs) has its tab's gate entries, as the tab's own row has.
use super::{chats, extend, file, pane, tabs, Row};

#[test]
fn an_entry_of_the_agents_block_has_the_entries_of_its_tab_and_a_heading_has_none() {
    let ts = tabs(&[pane("@1", "%5", "claude", true, ["", ""], "")]);
    let chats = chats(&ts, &file("", "agent"), true);
    let base = "display-menu -x M -y M -T ' x ' 'New tab' n { run-shell -b 'a' } '' Close x { run-shell -b 'b' }\n";
    let own = extend(base.to_string(), Some(&Row::Tab("@1".into())), &chats, 46);
    assert_ne!(own, base);
    assert_eq!(extend(base.to_string(), Some(&Row::Agent("@1".into())), &chats, 46), own);
    assert_eq!(extend(base.to_string(), Some(&Row::Agent("@2".into())), &chats, 46), base, "a tab with no chat has none");
    assert_eq!(extend(base.to_string(), Some(&Row::Nothing), &chats, 46), base);
}
