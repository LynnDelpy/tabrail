//! draw/block.rs: what is left out, a split tab, and the cells of a line: the mark, the name, the state at the right.
use super::{block, chat, fields, plain, ON};
use crate::draw::block::{lines, Show};
use crate::model::{tabs, Tab};

#[test]
fn a_shell_a_pane_too_narrow_and_a_pane_of_no_chat_have_no_block() {
    let shell = chat(1, "sh", "zsh", ("done", "", "", "1"));
    assert!(block(&[shell], 30).0.is_empty(), "no chat, no heading");
    let one = chat(1, "api", "claude", ("waiting", "", "", ""));
    assert!(lines(&[one], (3, 30), 1000, ON).0.is_empty(), "no room for the mark");
}

#[test]
fn a_split_tab_is_one_entry_and_its_name_is_the_tabs() {
    let panes: Vec<String> = [("%1", "1"), ("%2", "0")].iter().map(|(pane, active)| {
        let mut f = fields(1, "api", "claude", ("waiting", "", "", ""));
        (f[15], f[6]) = ((*pane).into(), (*active).into());
        f.join("\t")
    }).collect();
    let tab = tabs(&panes).remove(0);
    assert_eq!((tab.panes, tab.claude_any, block(&[tab], 30).0.iter().filter(|l| l.contains("api")).count()), (2, true, 1));
}

#[test]
fn a_line_is_the_mark_the_name_and_the_state_at_the_right_and_the_state_gives_way_first() {
    let mut one = chat(1, "averyveryverylongname", "claude", ("waiting", "", "", ""));
    let at = |t: &Tab, w: usize, shapes| lines(std::slice::from_ref(t), (w, 30), 1000, Show { on: true, shapes }).0.remove(1);
    assert_eq!(plain(&at(&one, 24, false)), " ● averyveryver waits 1m", "the name is cut to leave the state its 8 columns");
    assert_eq!(plain(&at(&one, 16, true)), " ◆ averyver wait", "narrower: the state is cut, the name keeps 8");
    assert!(at(&one, 24, false).starts_with("\x1b[38;2;243;139;168m ") || at(&one, 24, false).contains("\x1b[38;2;243;139;168m●"), "the mark has its class's colour");
    assert!(!at(&one, 24, false).contains("\x1b[1m"), "a tab that is not shown is no bolder than its row");
    one.current = true;
    assert!(at(&one, 24, false).contains("\x1b[1m"), "the shown tab's name is bold");
    one.name = "api\x1b[31m".into();
    assert!(!at(&one, 24, false).contains("\x1b[31m"), "a control character of a name is dropped, nothing can steer the terminal");
}
