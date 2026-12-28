//! agents/rows.rs with what a refused push or merge left (`@gate_wait`): the note after the topic, in the needs-you colour, cut after the topic's first 8
//! characters; the order of the rows, the widths of the columns and a row with no mark are as they were.
use super::super::{line, list, screen, widths, Entry};
use crate::model::{tabs, Tab, FIELDS, WAIT};

/// A Claude tab in window `index`, topic `name`, state `state`, `@gate_wait` as `raw`.
pub(super) fn tab(index: u32, name: &str, state: &str, raw: &str) -> Tab {
    let mut f = vec![String::new(); FIELDS.len()];
    let (id, pane) = (format!("@{index}"), format!("%{index}"));
    for (i, v) in [(0, id.as_str()), (1, &index.to_string()), (2, name), (4, "proj"), (6, "1"), (7, state), (8, "700"), (9, "2m"), (15, pane.as_str()),
                   (17, "claude"), (19, "0"), (24, "900"), (25, "5"), (WAIT, raw)] {
        f[i] = v.to_string();
    }
    tabs(&[f.join("\t")]).remove(0)
}

pub(super) fn plain(s: String) -> String {
    let (mut out, mut it) = (String::new(), s.chars());
    while let Some(c) = it.next() { if c == '\x1b' { it.by_ref().find(|&c| c == 'm'); } else { out.push(c); } }
    out
}

fn one(raw: &str) -> Entry {
    list(&[tab(1, "a topic", "waiting", raw)], 1000).remove(0)
}

#[test]
fn a_chat_that_was_refused_has_the_note_and_the_others_none() {
    let notes: Vec<String> = ["2;/r", "1;/r", "12;/r", "merge;/r", "", "x", "0;/r", "2"].iter().map(|r| one(r).note).collect();
    assert_eq!(notes, ["push blocked, 2 commits", "push blocked, 1 commit", "push blocked, 12 commits", "merge blocked", "", "", "", ""]);
}

#[test]
fn the_note_follows_the_topic_in_the_needs_you_colour() {
    let e = one("2;/r");
    let w = widths(&[one("2;/r")], 80);
    assert_eq!(plain(line(&e, false, w, 79, false)), "  ● ● waits  proj  a topic  push blocked, 2 commits");
    assert!(line(&e, false, w, 79, false).ends_with("a topic  \x1b[38;2;243;139;168mpush blocked, 2 commits\x1b[0m"), "waiting reads red, so does the note");
    assert_eq!(plain(line(&one("merge;/r"), true, w, 79, false)), "❯ ● ● waits  proj  a topic  merge blocked");
}

#[test]
fn a_row_with_no_gate_mark_adds_nothing_but_its_class_mark() {
    let (a, b) = (one(""), one("x"));
    let w = widths(std::slice::from_ref(&a), 40);
    assert_eq!(line(&a, true, w, 39, false), line(&b, true, w, 39, false));
    assert_eq!(line(&a, true, w, 39, false), "\x1b[38;2;180;190;254m❯ \x1b[38;2;243;139;168m● \x1b[38;2;243;139;168m● waits  \x1b[38;2;108;112;134mproj  \x1b[38;2;166;173;200ma topic\x1b[0m");
}

#[test]
fn a_narrow_panel_cuts_the_topic_to_its_first_8_characters_for_the_note_and_then_the_note() {
    let rows = list(&[tab(1, "a topic that is long", "waiting", "2;/r")], 1000);
    let w = widths(&rows, 70);
    assert_eq!(w, (7, 4));
    let at = |width| plain(line(&rows[0], false, w, width, false));   // 19 columns before the topic: the row is as wide as the panel
    assert_eq!(at(71), "  ● ● waits  proj  a topic that is long  push blocked, 2 commits");
    assert_eq!(at(59), "  ● ● waits  proj  a topic that is  push blocked, 2 commits", "the topic gives way to the note, whole");
    assert_eq!(at(47), "  ● ● waits  proj  a topic  push blocked, 2 co…", "down to its first 8 (a cut ending in a blank loses it), then the note is cut and says so");
    assert_eq!(at(32), "  ● ● waits  proj  a topic  pus…");
    assert_eq!(at(29), "  ● ● waits  proj  a topic  …", "one cell: only the mark of a cut");
    assert_eq!(at(24), "  ● ● waits  proj  a top", "no room left for the note");
    for width in 0..70 {
        assert!(at(width).chars().count() <= width.max(19), "{width}: {:?}", at(width));
    }
}

#[test]
fn a_marked_row_leaves_the_order_and_the_columns_of_the_others_alone() {
    let all = [tab(1, "idle", "idle", ""), tab(2, "waits", "waiting", "3;/r"), tab(3, "done", "done", "")];
    let marked = list(&all, 1000);
    let bare = list(&[tab(1, "idle", "idle", ""), tab(2, "waits", "waiting", ""), tab(3, "done", "done", "")], 1000);
    let names = |r: &[Entry]| r.iter().map(|e| e.topic.clone()).collect::<Vec<_>>();
    assert_eq!(names(&marked), names(&bare), "the state machine decides the order, the note does not");
    assert_eq!(widths(&marked, 60), widths(&bare, 60));
    let lines = |r: &[Entry]| screen(r, (0, 0, false), (60, 4), false).into_iter().map(plain).collect::<Vec<_>>();
    let (m, b) = (lines(&marked), lines(&bare));
    assert_eq!((&m[1], &m[2], &m[3]), (&b[1], &b[2], &b[3]), "the rows with no mark");
    assert_eq!(m[0], format!("{}  push blocked, 3 commits", b[0].trim_end()));
}

#[test]
fn a_note_is_plain_text_whatever_the_option_holds() {
    assert_eq!(one("2;/r\x1b[2J").note, "", "a control character in the repo is junk, not a note");
    assert!(!line(&one("2;/r"), false, widths(&[one("2;/r")], 40), 39, false).replace("\x1b[", "").contains(|c: char| c.is_control() && c != '\x1b'));
}
