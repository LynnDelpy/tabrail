//! model/wait.rs: the option read strictly, what the row and the note say, and whose pane's option a tab keeps.
use super::{parse, Wait};
use crate::model::{tabs, Tab, FIELDS, WAIT};

#[test]
fn the_option_is_read_strictly_and_junk_is_none() {
    assert_eq!(parse("2;/srv/repo-a"), Some(Wait::Push(2)));
    assert_eq!(parse("12;/srv/repo-a"), Some(Wait::Push(12)));
    assert_eq!(parse("merge;/srv/repo-a"), Some(Wait::Merge));
    assert_eq!(parse("2;/srv/a;b"), Some(Wait::Push(2)), "a repo is the rest of the text: a path may hold a semicolon");
    assert_eq!(parse("2;/srv/a;"), Some(Wait::Push(2)));
    for junk in ["", "x", "2", "merge", ";", ";/r", "2;", "merge;", "0;/r", "00;/r", "07;/r", "-1;/r", "+1;/r", "1.5;/r", " 2;/r", "2 ;/r", "two;/r", "Merge;/r",
                 "merges;/r", "99999999999999999999999;/r", "2;/r\n", "2;/r\x1b[2J", "merge;\x07", "2;\t"] {
        assert_eq!(parse(junk), None, "{junk:?}");
    }
}

#[test]
fn the_row_marks_the_count_and_the_note_says_it_whole() {
    let marks: Vec<String> = [Wait::Push(1), Wait::Push(2), Wait::Push(9), Wait::Push(10), Wait::Push(12), Wait::Merge].iter().map(Wait::mark).collect();
    assert_eq!(marks, [" ⇡1", " ⇡2", " ⇡9", " ⇡+", " ⇡+", " ⇡"]);
    let notes: Vec<String> = [Wait::Push(1), Wait::Push(2), Wait::Push(12), Wait::Merge].iter().map(Wait::note).collect();
    assert_eq!(notes, ["push blocked, 1 commit", "push blocked, 2 commits", "push blocked, 12 commits", "merge blocked"]);
}

/// One pane of window 1: `command` running in pane `id`, `active` or not, `claude_multi` the window's flag, `wait` its `@gate_wait`.
fn pane(id: &str, command: &str, active: bool, wait: &str, multi: &str) -> String {
    let mut f = vec![String::new(); FIELDS.len()];
    for (i, v) in [(0, "@1"), (1, "1"), (2, "x"), (4, "proj"), (6, if active { "1" } else { "0" }), (15, id), (17, command), (19, "0"), (28, multi), (WAIT, wait)] {
        f[i] = v.to_string();
    }
    f.join("\t")
}

fn wait_of(lines: &[String]) -> Option<Wait> {
    let t: Vec<Tab> = tabs(lines);
    assert_eq!(t.len(), 1);
    t.into_iter().next().and_then(|t| t.wait)
}

#[test]
fn a_tab_keeps_the_option_of_the_pane_that_runs_claude_whichever_is_active() {
    assert_eq!(wait_of(&[pane("%1", "claude", true, "2;/r", "")]), Some(Wait::Push(2)));
    assert_eq!(wait_of(&[pane("%1", "zsh", true, "", ""), pane("%2", "claude", false, "merge;/r", "")]), Some(Wait::Merge), "the shell is the active pane");
    assert_eq!(wait_of(&[pane("%1", "claude", true, "x", "")]), None, "junk");
    assert_eq!(wait_of(&[pane("%1", "claude", true, "", "")]), None, "no option");
}

#[test]
fn a_pane_that_does_not_run_claude_marks_nothing() {
    assert_eq!(wait_of(&[pane("%1", "zsh", true, "2;/r", "")]), None, "the option of a shell, or of a chat that has gone");
    assert_eq!(wait_of(&[pane("%1", "zsh", true, "2;/r", ""), pane("%2", "vim", false, "2;/r", "")]), None);
}

#[test]
fn two_claudes_follow_the_winner_and_the_other_chats_mark_is_its_own() {
    let two = |first: &str, second: &str, multi: &str| wait_of(&[pane("%1", "claude", true, first, multi), pane("%2", "claude", false, second, multi)]);
    assert_eq!(two("", "3;/r", "%2"), Some(Wait::Push(3)), "the winner is refused");
    assert_eq!(two("3;/r", "", "%2"), None, "the other chat is refused: its mark is its own, the row is the winner's");
    assert_eq!(two("3;/r", "", "%1"), Some(Wait::Push(3)));
    assert_eq!(two("3;/r", "4;/r", "%1"), Some(Wait::Push(3)));
    assert_eq!(two("3;/r", "4;/r", ""), Some(Wait::Push(3)), "no flag: the first Claude, as Tab::chat says");
    assert_eq!(two("", "4;/r", "%9"), None, "a flag that names no pane of the tab: the first");
}
