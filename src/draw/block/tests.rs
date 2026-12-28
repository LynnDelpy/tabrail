//! draw/block.rs: the order, the note line, the budget, what is left out, the line's cells and the rows. Now is 1000 throughout.
use super::{lines, take, Show};
use crate::draw::Row;
use crate::model::{tabs, Tab, FIELDS};

mod cells;
mod rows;
mod screen;

pub(super) const ON: Show = Show { on: true, shapes: false };

/// Window INDEX named NAME in group `proj`, running COMMAND: `@claude` STATE (since 700, written at 940), `@claude_waits` WAITS, `@gate_wait` GATE, `@finished` FIN.
pub(super) fn fields(index: usize, name: &str, command: &str, (state, waits, gate, fin): (&str, &str, &str, &str)) -> Vec<String> {
    let mut f = vec![String::new(); FIELDS.len()];
    for (i, v) in [(0, format!("@{index}")), (1, index.to_string()), (2, name.into()), (4, "proj".into()), (6, "1".into()), (7, state.into()), (8, "700".into()), (9, "2m".into()), (10, fin.into()),
                   (15, format!("%{index}")), (17, command.into()), (19, "0".into()), (24, "940".into()), (25, waits.into()), (31, gate.into())] {
        f[i] = v;
    }
    f
}

pub(super) fn chat(index: usize, name: &str, command: &str, states: (&str, &str, &str, &str)) -> Tab {
    tabs(&[fields(index, name, command, states).join("\t")]).remove(0)
}

pub(super) fn plain(line: &str) -> String {
    let mut esc = false;
    line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect()
}

/// The block at `height` rows and 30 columns as plain lines, blanks at the ends cut, and its rows.
fn block(all: &[Tab], height: usize) -> (Vec<String>, Vec<Row>) {
    let (l, r) = lines(all, (30, height), 1000, ON);
    (l.iter().map(|l| plain(l).trim_end().to_string()).collect(), r)
}

fn names(text: &[String]) -> Vec<String> {
    text.iter().filter(|l| l.chars().nth(3) == Some('c')).map(|l| l.chars().skip(3).take(3).collect()).collect()
}

fn twelve(gate: &str) -> Vec<Tab> {
    let all = [("idle", "", "", ""), ("idle", "", "", ""), ("done", "", "", "1"), ("done", "", "", "1"), ("writing", "", "", ""), ("thinking", "", "", ""), ("failed", "", "", ""),
               ("failed", "", "", ""), ("waiting", "", "", ""), ("waiting", "", "", ""), ("idle", "", gate, ""), ("done", "", "", "")];
    all.iter().enumerate().map(|(i, s)| chat(i + 1, &format!("c{:02}", i + 1), "claude", *s)).collect()
}

#[test]
fn the_chats_are_ordered_needs_you_failed_working_done_idle() {
    // c09 c10 wait and c11 idles with a refused push: needs you; c07 c08 failed; c05 c06 work; c03 c04 are done and unseen; c12 is done and seen: idle with c01 c02
    assert_eq!(names(&block(&twelve("2;/r"), 60).0), ["c09", "c10", "c11", "c07", "c08", "c05", "c06", "c03", "c04", "c01", "c02", "c12"]);
}

#[test]
fn inside_a_class_the_oldest_wait_comes_first_then_the_window_order() {
    let all: Vec<Tab> = [("1", ""), ("2", "30"), ("3", "20"), ("4", "20")].iter().map(|(i, w)| chat(i.parse().unwrap(), &format!("c0{i}"), "claude", ("waiting", w, "", ""))).collect();
    assert_eq!(names(&block(&all, 30).0), ["c03", "c04", "c02", "c01"]);
}

#[test]
fn a_refused_push_or_merge_is_a_note_line_of_the_same_row_under_its_entry() {
    let all = vec![chat(1, "api", "claude", ("writing", "", "2;/r", "")), chat(2, "web", "claude", ("writing", "", "", "")), chat(3, "old", "claude", ("idle", "", "merge;/r", ""))];
    let (text, rows) = block(&all, 30);
    let want = [" AGENTS".to_string(), format!(" ● {:<24} 5m", "api"), "   push blocked, 2 commits".into(), " ● old".into(), "   merge blocked".into(),
                format!(" ● {:<24} 5m", "web"), " PROJECTS".into()];
    assert_eq!(text, want);
    let ids: Vec<String> = rows.iter().map(|r| match r { Row::Agent(id) => id.clone(), _ => "-".into() }).collect();
    assert_eq!(ids, ["-", "@1", "@1", "@3", "@3", "@2", "-"], "every line of an entry, its note too, names the window");
}

#[test]
fn a_third_of_the_pane_is_the_most_and_the_rest_is_plus_n_more_counting_chats() {
    let (text, rows) = block(&twelve(""), 30);
    assert_eq!((text.len(), text[0].as_str(), text[8].as_str(), text[9].as_str()), (10, " AGENTS", " +5 more", " PROJECTS"), "{text:?}");
    assert!(rows.iter().enumerate().all(|(i, r)| matches!(r, Row::Agent(_)) == (1..8).contains(&i)), "headings and `+N more` are no chat's");
    let (text, _) = block(&twelve(""), 20);
    assert_eq!((text.len(), text[4].as_str()), (6, " +9 more"), "20 rows are 6 lines: both headings, 3 chats, the more line");
    assert!(block(&twelve(""), 19).0.is_empty() && lines(&twelve(""), (30, 20), 1000, Show::default()).0.is_empty(), "19 rows or the setting off: none");
}

#[test]
fn an_entry_and_its_note_go_together_or_both_into_more() {
    let all: Vec<Tab> = (1..=3).map(|i| chat(i, &format!("c0{i}"), "claude", ("writing", "", "1;/r", ""))).collect();
    let (text, _) = block(&all, 20);
    assert_eq!(names(&text), ["c01"], "room 4: one entry and its note, then the more line: {text:?}");
    assert_eq!((text[2].as_str(), text[3].as_str()), ("   push blocked, 1 commit", " +2 more"), "two chats, not four lines");
    for (sizes, room, want) in [(&[1; 12][..], 8, 7), (&[2, 2][..], 3, 1), (&[2, 2][..], 4, 2), (&[2, 2, 1][..], 4, 1), (&[1, 1][..], 2, 2), (&[1, 1, 1][..], 2, 1), (&[][..], 4, 0)] {
        assert_eq!(take(sizes, room), want, "{sizes:?} in {room}");
    }
}
