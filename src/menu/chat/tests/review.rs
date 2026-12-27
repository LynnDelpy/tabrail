//! menu/chat.rs and chat/review.rs: the Review entry of a chat with a mark: its label, its place and the height it needs, and when it is not there.
use super::{chats, file, pane};
use crate::{draw::Row, menu::chat::{extend, lazygit::Lazygit, review::{review_on, TALL_REVIEW}, TALL}, model::{tabs, Tab, WAIT}};
use std::{cell::Cell, rc::Rc, time::{Duration, Instant}};

/// A Claude tab (window `@1`, pane `%5`) whose `@gate_wait` reads `raw`.
fn marked(raw: &str) -> Vec<Tab> {
    let mut f: Vec<String> = pane("@1", "%5", "claude", true, ["", ""], "").split('\t').map(String::from).collect();
    f[WAIT] = raw.into();
    tabs(&[f.join("\t")])
}

fn review(raw: &str, on: bool) -> String {
    chats(&marked(raw), &file("", "r"), on).remove("@1").unwrap().review
}

#[test]
fn a_push_mark_says_how_many_and_a_merge_mark_does_not_and_both_run_the_script_for_the_chats_pane() {
    let run = "9 { run-shell -b \"#{@tabrail_dir}/tabrail-gate review '%5' '#{client_name}'\" }";
    assert_eq!(review("2;/r/repo", true), format!(" 'Review (2)' {run}"));
    assert_eq!(review("12;/r/repo", true), format!(" 'Review (12)' {run}"));
    assert_eq!(review("merge;/r/repo", true), format!(" 'Review' {run}"));
}

#[test]
fn a_chat_with_no_mark_or_a_junk_one_or_the_review_off_has_no_entry_and_the_gates_eight_are_as_they_were() {
    for raw in ["", "0;/r", "x", "2", "merge", "2;"] {
        assert_eq!(review(raw, true), "", "{raw:?}");
    }
    assert_eq!(review("2;/r/repo", false), "");
    let plain = chats(&marked(""), &file("", "p"), true).remove("@1").unwrap().gate;
    assert_eq!(chats(&marked("2;/r/repo"), &file("", "p"), true).remove("@1").unwrap().gate, plain, "the eight do not change with a mark");
    assert_eq!(plain.matches("tabrail-gate set").count(), 8);
}

#[test]
fn the_entry_needs_one_row_more_than_the_eight_and_is_left_out_below_that() {
    let c = chats(&marked("2;/r/repo"), &file("", "h"), true);
    let base = "display-menu -x M -y M -T ' x ' 'New tab' n { run-shell -b 'a' } '' Close x { run-shell -b 'b' }\n";
    let at = |height| extend(base.to_string(), Some(&Row::Tab("@1".into())), &c, height);
    assert_eq!((TALL, TALL_REVIEW), (22, 23));
    assert_eq!(at(21), base, "no room for the eight: Rename and Close stay");
    assert!(at(22).contains("'  Push blocked' 1") && !at(22).contains("Review"), "22: the eight, no Review");
    for height in [23, 46] {
        let out = at(height);
        assert!(out.contains("'  Push blocked' 1") && out.contains("{ run-shell -b '#{@tabrail_dir}/tabrail-gate set merge unset %5' } 'Review (2)' 9 {") && out.ends_with("\" }\n"), "{height}: {out}");
    }
    let plain = chats(&marked(""), &file("", "h2"), true);
    assert_eq!(extend(base.to_string(), Some(&Row::Tab("@1".into())), &plain, 46).matches('\n').count(), 1, "an unmarked tab: one line, no entry");
}

#[test]
fn lazygit_is_asked_for_only_while_a_tab_is_marked_and_the_review_not_off_once_a_minute_over_many_frames() {
    let asks = Rc::new(Cell::new(0));
    let a = asks.clone();
    let mut lazygit = Lazygit::with(Box::new(move || { a.set(a.get() + 1); true }));
    let t0 = Instant::now();
    let (none, some) = (marked(""), marked("2;/r/repo"));
    assert!(!review_on(&none, &file("", "a"), &mut lazygit, t0) && asks.get() == 0, "no tab is marked: no ask");
    assert!(!review_on(&some, &file("review off\n", "b"), &mut lazygit, t0) && asks.get() == 0, "the review is off: no ask");
    let seen: Vec<bool> = (0..30).map(|i| review_on(&some, &file("review on\nreview maybe\n", "c"), &mut lazygit, t0 + Duration::from_millis(i * 300))).collect();
    assert!(seen.iter().all(|&on| on) && asks.get() == 1, "thirty frames, one ask: {}", asks.get());
    assert!(review_on(&some, &file("", "d"), &mut lazygit, t0 + Duration::from_secs(61)) && asks.get() == 2);
    let mut off = Lazygit::with(Box::new({ let a = asks.clone(); move || { a.set(a.get() + 10); true } }));
    assert!(!review_on(&some, &file("menu off\n", "m"), &mut off, t0) && asks.get() == 2, "the chat menu is off: no entry at all, so no ask");
    let mut absent = Lazygit::with(Box::new(|| false));
    assert!(!review_on(&some, &file("", "e"), &mut absent, t0), "lazygit not on PATH: no entry");
}
