//! agents/rows.rs: the pane `r` reviews, `Entry.review`: the chat's (`Tab::chat`, which is not `pane` for a tab of one pane), and none where nothing waits.
use super::super::list;
use crate::model::{tabs, FIELDS, MULTI, WAIT};

/// One pane's line: window `@1`, pane `pane`, claude, with `@gate_wait` `raw` and the window's flag naming `flag`.
fn pane(pane: &str, raw: &str, flag: &str) -> String {
    let mut f = vec![String::new(); FIELDS.len()];
    for (i, v) in [(0, "@1"), (1, "1"), (2, "topic"), (4, "proj"), (6, "1"), (7, "waiting"), (8, "700"), (9, "2m"), (15, pane), (17, "claude"), (19, "0"), (24, "900"), (25, "5"), (MULTI, flag), (WAIT, raw)] {
        f[i] = v.to_string();
    }
    f.join("\t")
}

fn review(lines: &[String]) -> Vec<(String, String)> {
    list(&tabs(lines), 1000).into_iter().map(|e| (e.pane, e.review)).collect()
}

#[test]
fn a_marked_chat_is_reviewed_by_its_own_pane_where_it_has_one_and_an_unmarked_one_has_none() {
    assert_eq!(review(&[pane("%4", "2;/r", "")]), [(String::new(), "%4".to_string())], "a tab of one pane: no jump pane, the chat's pane all the same");
    assert_eq!(review(&[pane("%4", "merge;/r", "")])[0].1, "%4");
    for raw in ["", "0;/r", "x", "2"] {
        assert_eq!(review(&[pane("%4", raw, "")])[0].1, "", "{raw:?}");
    }
}

#[test]
fn in_a_tab_of_two_claudes_it_is_the_winners_mark_that_is_reviewed() {
    let two = |flag: &str| review(&[pane("%4", "2;/first", flag), pane("%5", "7;/second", flag)]);
    assert_eq!(two("%5")[0].1, "%5", "the flag names the second");
    assert_eq!(two("")[0].1, "%4", "no flag: the first");
    let one = review(&[pane("%4", "", "%5"), pane("%5", "7;/second", "%5")]);
    assert_eq!(one[0].1, "%5", "the winner is marked, the other is not");
    assert_eq!(review(&[pane("%4", "2;/first", "%5"), pane("%5", "", "%5")])[0].1, "", "the other chat's mark is its own: the winner has none");
}
