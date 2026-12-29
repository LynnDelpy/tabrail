//! menu/chat.rs: the gate's entries of a Claude tab: which pane they are about, the marks, what default resolves to, and when there are none.
use super::{entries, extend, items, resolve, Chat};
use crate::{draw::Row, model::{tabs, Tab, FIELDS, GATE, MULTI}, settings::file::File};
use std::{collections::HashMap, fs};

mod agent;
mod done;
mod label;
mod review;

/// One pane's `list-panes` line: window `win`, pane `id` running `command`, active or not, with the gate's own values `push` and `merge`.
fn pane(win: &str, id: &str, command: &str, active: bool, gate: [&str; 2], flag: &str) -> String {
    let mut f = vec![""; FIELDS.len()];
    for (i, v) in [(0, win), (1, &win[1..]), (2, "work"), (3, "1"), (6, if active { "1" } else { "0" }), (15, id), (17, command), (18, "/r/repo"), (19, "0"),
                   (20, "host"), (MULTI, flag), (GATE, gate[0]), (GATE + 1, gate[1])] {
        f[i] = v;
    }
    f.join("\t")
}

fn file(text: &str, name: &str) -> File {
    let p = std::env::temp_dir().join(format!("tabrail-menu-chat-{name}-{}", std::process::id()));
    fs::write(&p, text).unwrap();
    let f = File::load(Some(p.clone()));
    let _ = fs::remove_file(p);
    f
}

fn chats(ts: &[Tab], f: &File, review: bool) -> HashMap<String, Chat> { items(ts, f, &mut |p| Some((p == "/r/repo").then(|| "git@h:org-a/repo-a".to_string())), review) }

fn menus(ts: &[Tab], f: &File) -> HashMap<String, String> { chats(ts, f, true).into_iter().map(|(id, c)| (id, c.gate + &c.review)).collect() }

#[test]
fn a_chat_with_values_of_its_own_gets_them_ticked_and_each_entry_sets_that_pane() {
    let ts = tabs(&[pane("@1", "%5", "claude", true, ["allowed", ""], "")]);
    let m = &menus(&ts, &file("project git@h:org-a/repo-a blocked once\n", "own"))["@1"];
    for want in ["'✓ Push allowed' 3 { run-shell -b '#{@tabrail_dir}/tabrail-gate set push allowed %5' }", "'  Push blocked' 1 {", "'  Push once' 2 {",
                 "'  Push default (blocked)' 4 { run-shell -b '#{@tabrail_dir}/tabrail-gate set push unset %5' }", "'✓ Merge default (once)' 8 { run-shell -b '#{@tabrail_dir}/tabrail-gate set merge unset %5' }",
                 "'  Merge allowed' 7 {"] {
        assert!(m.contains(want), "{want} in {m}");
    }
    assert!(m.starts_with(" '' '") && m.matches(" ''").count() == 2, "a separator before each of the two groups: {m}");
}

#[test]
fn a_value_that_is_none_of_the_three_is_no_value_and_default_is_ticked() {
    let ts = tabs(&[pane("@1", "%5", "claude", true, ["yes", "maybe"], "")]);
    let m = &menus(&ts, &file("push allowed\n", "junk"))["@1"];
    assert!(m.contains("'✓ Push default (allowed)' 4") && m.contains("'✓ Merge default (blocked)' 8") && !m.contains("✓ Push yes"), "{m}");
}

#[test]
fn default_is_what_tabrail_gate_resolves_the_last_line_of_the_url_then_the_global_value_then_blocked() {
    let f = file("push once\nmerge junk\nproject git@h:org-a/repo-a allowed allowed\nproject git@h:org-a/repo-a  blocked\r\nproject git@h:org-x/y once once\nproject git@h:org-b/b junk allowed\n", "res");
    let r = |url: Option<&str>, kind| resolve(&f, url, kind).to_string();
    assert_eq!([r(Some("git@h:org-a/repo-a"), "push"), r(Some("git@h:org-a/repo-a"), "merge")], ["blocked", "blocked"], "the last line decides, a missing merge is junk");
    assert_eq!([r(Some("git@h:org-b/b"), "push"), r(Some("git@h:org-b/b"), "merge")], ["once", "allowed"], "a junk push falls through to the global one, the merge of the line stands");
    assert_eq!([r(Some("git@h:other/c"), "push"), r(None, "push"), r(None, "merge")], ["once", "once", "blocked"]);
}

#[test]
fn the_menu_is_about_the_claude_pane_the_winner_of_two_else_the_first_not_the_active_one() {
    let two = |flag: &str| tabs(&[pane("@1", "%5", "claude", false, ["once", ""], flag), pane("@1", "%6", "claude", false, ["allowed", ""], flag), pane("@1", "%7", "bash", true, ["", ""], flag)]);
    let f = file("", "split");
    assert!(menus(&two("%6"), &f)["@1"].contains("'✓ Push allowed' 3 { run-shell -b '#{@tabrail_dir}/tabrail-gate set push allowed %6' }"), "the flag names %6");
    assert!(menus(&two(""), &f)["@1"].contains("'✓ Push once' 2 { run-shell -b '#{@tabrail_dir}/tabrail-gate set push once %5' }"), "no flag: the first");
    assert!(menus(&two("%7"), &f)["@1"].contains("set push once %5"), "a flag that names no Claude pane is none");
    let one = tabs(&[pane("@1", "%5", "bash", true, ["", ""], ""), pane("@1", "%6", "claude", false, ["allowed", ""], "")]);
    assert!(menus(&one, &f)["@1"].contains("'✓ Push allowed' 3") && two("%6")[0].chat().unwrap().pane == "%6" && one[0].chat().unwrap().pane == "%6");
    for flag in ["%6", "", "%7"] {
        assert_eq!(two(flag)[0].chat().unwrap().pane, two(flag)[0].jump_pane(), "in a tab of several panes the chat is where Alt+0 gives the keyboard (flag {flag:?})");
    }
}

#[test]
fn no_claude_the_dashboard_or_menu_off_means_no_entries() {
    let shell = tabs(&[pane("@1", "%5", "bash", true, ["", ""], "")]);
    assert!(menus(&shell, &file("", "a")).is_empty() && menus(&shell, &file("menu off\n", "b")).is_empty());
    let claude = tabs(&[pane("@1", "%5", "claude", true, ["", ""], "")]);
    assert!(menus(&claude, &file("menu off\n", "c")).is_empty() && menus(&claude, &file("menu on\nmenu off\n", "d")).is_empty());
    assert_eq!(menus(&claude, &file("menu maybe\n", "e")).len(), 1, "a value the key does not know is its default, on");
    let mut dash = pane("@1", "%5", "claude", true, ["", ""], "").split('\t').map(String::from).collect::<Vec<_>>();
    dash[26] = "1".into();
    assert!(menus(&tabs(&[dash.join("\t")]), &file("", "f")).is_empty());
}

#[test]
fn the_entries_come_after_the_rows_own_items_and_only_for_a_tab_row() {
    let ts = tabs(&[pane("@1", "%5", "claude", true, ["", ""], "")]);
    let chats = chats(&ts, &file("", "ext"), true);
    let base = "display-menu -x M -y M -T ' x ' 'New tab' n { run-shell -b 'a' } '' Close x { run-shell -b 'b' }\n";
    let out = extend(base.to_string(), Some(&Row::Tab("@1".into())), &chats, 46);
    assert!(out.starts_with(&base[..base.len() - 1]) && out.contains(" Close x { run-shell -b 'b' } '' '  Push blocked' 1") && out.ends_with("}\n"), "{out}");
    assert_eq!(extend(base.to_string(), Some(&Row::Tab("@2".into())), &chats, 46), base);
    assert_eq!(extend(base.to_string(), Some(&Row::Group("g".into(), None, None)), &chats, 46), base);
    assert_eq!(extend(base.to_string(), None, &chats, 46), base);
    assert_eq!(extend(base.to_string(), Some(&Row::Tab("@1".into())), &chats, 21), base, "tmux shows no menu taller than the terminal: Rename and Close stay");
    assert_ne!(extend(base.to_string(), Some(&Row::Tab("@1".into())), &chats, 22), base);
    assert_eq!(entries(ts[0].chat().unwrap(), Some(["blocked", "blocked"])).matches("tabrail-gate set").count(), 8);
}
