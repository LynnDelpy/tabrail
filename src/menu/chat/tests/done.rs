//! menu/chat/done.rs: the done switch: its label and press for each value, the chat's pane, the `%N` check, and the height it needs with and without the Review entry.
use super::{chats, file, pane};
use crate::{draw::Row, menu::chat::{done::{done_entry, TALL_DONE}, extend, review::TALL_REVIEW, TALL}, model::{tabs, Seat, Tab, DONE, WAIT}};

/// Panes of window `@1` as (id, command, `@notify_done`, active), the flag naming the winner; the first of them carries the mark `wait`.
fn tab(panes: &[(&str, &str, &str, bool)], flag: &str, wait: &str) -> Vec<Tab> {
    let lines: Vec<String> = panes.iter().enumerate().map(|(i, (id, cmd, done, active))| {
        let mut f: Vec<String> = pane("@1", id, cmd, *active, ["", ""], flag).split('\t').map(String::from).collect();
        f[DONE] = (*done).into();
        if i == 0 { f[WAIT] = wait.into(); }
        f.join("\t")
    }).collect();
    tabs(&lines)
}

fn entry(done: &str) -> String { chats(&tab(&[("%5", "claude", done, true)], "", ""), &file("", "done-entry"), true).remove("@1").unwrap().done }

const SET: &str = "set-buffer -b sidebar-refresh x }";

#[test]
fn the_entry_reads_the_chats_value_and_one_press_switches_it_by_a_tmux_set_option_on_its_pane() {
    assert_eq!(entry(""), format!(" '' 'Tell me when it is done: on' 0 {{ set-option -p -t '%5' @notify_done off ; {SET}"), "an absent option is on, a press sets it off");
    assert_eq!(entry("off"), format!(" '' 'Tell me when it is done: off' 0 {{ set-option -pu -t '%5' @notify_done ; {SET}"), "off: a press takes the option away");
    for other in ["on", "OFF", " off", "off ", "yes", "0", "offf", "x;y"] {
        assert_eq!(entry(other), entry(""), "{other:?} is anything but off: on");
    }
}

#[test]
fn the_chat_is_the_pane_the_menu_is_about_and_its_value_is_the_one_shown_not_another_panes() {
    let two = |flag: &str| tab(&[("%5", "claude", "off", false), ("%6", "claude", "", false), ("%7", "bash", "off", true)], flag, "");
    let done = |ts: &[Tab]| chats(ts, &file("", "done-split"), true).remove("@1").unwrap().done;
    assert!(done(&two("%6")).contains("'Tell me when it is done: on' 0 { set-option -p -t '%6' @notify_done off ;"), "the winner %6, whose own value is none");
    assert!(done(&two("")).contains("'Tell me when it is done: off' 0 { set-option -pu -t '%5' @notify_done ;"), "no flag: the first Claude, %5, which says off");
    assert!(done(&two("%7")).contains("'%5'"), "a flag that names a shell is none");
    let one = tab(&[("%4", "bash", "off", true), ("%5", "claude", "", false)], "", "");
    assert!(done(&one).contains("'Tell me when it is done: on' 0 { set-option -p -t '%5'"), "a shell pane's off is not the chat's");
}

#[test]
fn the_press_is_run_for_a_pane_id_and_nothing_else() {
    let seat = |pane: &str| Seat { pane: pane.into(), path: "/r;{x}'".into(), push: String::new(), merge: String::new(), wait: String::new(), done: String::new() };
    assert!(done_entry(&seat("%5")).contains("-t '%5'") && done_entry(&seat("%123")).contains("-t '%123'"));
    for bad in ["", "%", "5", "%a", "%5'", "%5 x", "%5;kill-server", "%-1", "%5\n", "'%5'", "@5", " %5"] {
        assert_eq!(done_entry(&seat(bad)), "", "{bad:?} is no pane id: no entry");
    }
    let hostile = done_entry(&seat("%5"));
    assert!(!hostile.contains("/r") && hostile.matches('\'').count() == 6 && hostile.matches('{').count() == 1, "the folder is never in the text: {hostile}");
}

#[test]
fn it_needs_two_rows_past_the_eight_and_three_where_the_review_entry_is_there_and_the_others_keep_theirs() {
    assert_eq!((TALL, TALL_REVIEW, TALL_DONE), (22, 23, 24));
    let base = "display-menu -x M -y M -T ' x ' 'New tab' n { run-shell -b 'a' } '' Close x { run-shell -b 'b' }\n";
    let at = |c: &_, height| extend(base.to_string(), Some(&Row::Tab("@1".into())), c, height);
    let (plain, marked) = (chats(&tab(&[("%5", "claude", "", true)], "", ""), &file("", "done-t1"), true), chats(&tab(&[("%5", "claude", "", true)], "", "2;/r/repo"), &file("", "done-t2"), true));
    let has = |s: &str, what: &str| s.contains(what);
    for (height, gate, review, done) in [(21, false, false, false), (22, true, false, false), (23, true, true, false), (24, true, true, false), (25, true, true, true), (46, true, true, true)] {
        let out = at(&marked, height);
        assert_eq!([has(&out, "Push blocked"), has(&out, "Review (2)"), has(&out, "Tell me when it is done")], [gate, review, done], "a marked chat at {height}: {out}");
    }
    for (height, review, done) in [(22, false, false), (23, false, false), (24, false, true), (25, false, true), (46, false, true)] {
        let out = at(&plain, height);
        assert_eq!([has(&out, "Review"), has(&out, "Tell me when it is done")], [review, done], "an unmarked chat at {height}: {out}");
    }
    let out = at(&marked, 25);
    assert!(out.contains("'Review (2)' 9 {") && out.contains("\" } '' 'Tell me when it is done: on' 0 { set-option") && out.ends_with(&format!("{SET}\n")), "after Review, behind a separator: {out}");
    assert!(at(&plain, 24).contains("-t '%5' @notify_done off ; set-buffer -b sidebar-refresh x }\n") && at(&plain, 24).contains("unset %5' } '' 'Tell me when it is done: on' 0 {"), "after the eight");
    assert_eq!(at(&plain, 23), at(&plain, 22), "the rows of the menu at 22 and 23 are what they were");
}

#[test]
fn it_does_not_depend_on_the_gate_row_or_the_review_and_goes_with_the_chat_menu() {
    let ts = tab(&[("%5", "claude", "off", true)], "", "");
    let done = |text: &str, name: &str| chats(&ts, &file(text, &format!("done-{name}")), true).remove("@1").map(|c| c.done);
    let on = done("", "g0");
    assert!(on.as_deref().is_some_and(|d| d.contains("it is done: off")));
    assert_eq!(done("gate off\n", "g1"), on, "the gate row is nothing to it");
    assert_eq!(done("review off\ngate off\n", "g2"), on);
    assert_eq!(done("menu off\n", "g3"), None, "the chat menu off takes the whole chat's entries away");
}

mod room;
