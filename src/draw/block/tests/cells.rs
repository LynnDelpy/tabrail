//! draw/block.rs: what is left out, a split tab, and the cells of a line: the mark, the name, the state at the right.
use super::{block, chat, fields, plain, ON};
use crate::draw::block::{lines, Show};
use crate::{model::{tabs, Tab}, settings::file::File};
use std::fs;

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
    assert!(at(&one, 24, false).contains("\x1b[38;2;243;139;168mwaits 1m"), "the state has its kind's colour (wait), not the dim of the heading");
    assert!(!at(&one, 24, false).contains("\x1b[1m"), "a tab that is not shown is no bolder than its row");
    one.current = true;
    assert!(at(&one, 24, false).contains("\x1b[1m"), "the shown tab's name is bold");
    one.name = "api\x1b[31m".into();
    assert!(!at(&one, 24, false).contains("\x1b[31m"), "a control character of a name is dropped, nothing can steer the terminal");
}

fn file(text: &str, name: &str) -> File {
    let p = std::env::temp_dir().join(format!("tabrail-block-{name}-{}", std::process::id()));
    fs::write(&p, text).unwrap();
    let f = File::load(Some(p.clone()));
    let _ = fs::remove_file(p);
    f
}

#[test]
fn the_setting_file_gives_the_block_its_marks_and_its_switch_and_the_variable_only_switches_it_off() {
    for (text, force, want) in [("", None, (true, false)), ("marks shapes\n", None, (true, true)), ("agents off\nmarks shapes\n", None, (false, true)), ("marks shapes\n", Some("off"), (false, true)),
                                ("agents on\n", Some("off"), (false, false)), ("agents off\n", Some(""), (false, false))] {
        let s = Show::of(&file(text, "show"), force);
        assert_eq!((s.on, s.shapes), want, "{text:?} {force:?}");
    }
}

#[test]
fn a_note_too_long_for_the_pane_ends_in_an_ellipsis_and_the_dashboard_is_no_chat() {
    let one = chat(1, "api", "claude", ("waiting", "", "12;/r", ""));
    let at = |t: &Tab, w| lines(std::slice::from_ref(t), (w, 30), 1000, ON).0.iter().map(|l| plain(l)).collect::<Vec<_>>();
    assert_eq!(at(&one, 30)[2], format!("   push blocked, 12 commits{}", " ".repeat(3)));
    assert_eq!(at(&one, 20)[2], "   push blocked, 12…", "cut to the width, the last column the ellipsis");
    let mut dash = chat(2, "dashboard", "claude", ("waiting", "", "", ""));
    dash.dash = true;
    assert!(lines(&[dash], (30, 30), 1000, ON).0.is_empty(), "the pinned dashboard row is no entry");
}
