//! look/class.rs: the class of every state status.rs knows, in a table, and the marks. Now is 1000 throughout.
use super::{of, Class::*};
use crate::model::{tabs, Tab, FIELDS};

/// One pane per line of PANES: (pane id, command, active). Its window's `@claude` is STATE (written at 900, `2m` took), `@finished` FINISHED, `@gate_wait` WAIT.
fn split(panes: &[(&str, &str, bool)], state: &str, finished: &str, wait: &str) -> Tab {
    let lines: Vec<String> = panes.iter().map(|(pane, command, active)| {
        let mut f = vec![String::new(); FIELDS.len()];
        for (i, v) in [(0, "@1"), (1, "1"), (2, "w"), (4, "proj"), (6, if *active { "1" } else { "0" }), (7, state), (8, "700"), (9, "2m"), (10, finished),
                       (15, pane), (17, command), (19, "0"), (24, "900"), (31, wait)] {
            f[i] = v.to_string();
        }
        f.join("\t")
    }).collect();
    tabs(&lines).remove(0)
}

fn tab(command: &str, state: &str, finished: &str, wait: &str) -> Tab {
    split(&[("%1", command, true)], state, finished, wait)
}

fn rec(mut t: Tab, state: &str, at: i64) -> Tab {
    t.record = Some((state.into(), at));
    t
}

#[test]
fn every_state_status_knows_has_its_class() {
    for (state, fin, class) in [("waiting", "", NeedsYou), ("failed", "", Failed), ("failed", "1", Failed), ("idle", "", Idle), ("idle", "1", Idle),
                                ("done", "1", Done), ("done", "", Idle), ("thinking", "", Working), ("writing", "", Working), ("running", "", Working),
                                ("reading", "", Working), ("searching", "", Working), ("delegating", "", Working), ("somethingnew", "", Working),
                                ("waiting", "1", NeedsYou), ("writing", "1", Working)] {
        assert_eq!(of(&tab("claude", state, fin, ""), 1000), Some(class), "{state} finished={fin:?}");
    }
}

#[test]
fn the_records_correction_is_the_class_the_row_reads() {
    // (state, record, when: newer than the state's 900 and 3 s old, or not): what the row reads becomes the class
    for (state, record, at, fin, class) in [("done", "shell", 950, "1", Working), ("idle", "shell", 950, "", Working), ("done", "busy", 950, "1", Working),
                                            ("idle", "busy", 950, "", Working), ("writing", "shell", 950, "", Working), ("waiting", "shell", 950, "", Working),
                                            ("waiting", "busy", 950, "", Working), ("writing", "idle", 950, "", Idle), ("waiting", "idle", 950, "", Idle),
                                            ("writing", "idle", 998, "", Working), ("writing", "idle", 800, "", Working), ("failed", "idle", 950, "", Failed),
                                            ("done", "idle", 950, "1", Done), ("waiting", "busy", 998, "", NeedsYou), ("idle", "busy", 999, "", Idle)] {
        assert_eq!(of(&rec(tab("claude", state, fin, ""), record, at), 1000), Some(class), "{state} {record}@{at}");
    }
}

#[test]
fn a_blocked_push_or_merge_needs_you_whatever_the_state_is() {
    for state in ["idle", "done", "writing", "failed", "waiting", ""] {
        assert_eq!(of(&tab("claude", state, "", "2;/r"), 1000), Some(NeedsYou), "{state}");
        assert_eq!(of(&tab("claude", state, "1", "merge;/r"), 1000), Some(NeedsYou), "{state} merge");
    }
    assert_eq!(of(&tab("claude", "idle", "", "0;/r"), 1000), Some(Idle), "a count of 0 is no mark");
    assert_eq!(of(&tab("claude", "idle", "", "junk"), 1000), Some(Idle));
    assert_eq!(of(&tab("zsh", "idle", "", "2;/r"), 1000), None, "no Seat runs claude: the mark is not read");
}

#[test]
fn a_tab_with_no_claude_has_no_class_and_a_crashed_claudes_leftover_is_none() {
    for state in ["waiting", "done", "failed", "writing", "", "idle"] {
        assert_eq!(of(&tab("zsh", state, "1", ""), 1000), None, "{state}");
    }
}

#[test]
fn a_chat_with_no_state_is_idle_whatever_the_pane_next_to_it_does() {
    // the active pane is a shell whose command failed 3 s ago, ran 10 s, and finished out of sight: its own() says fail, busy or done
    let mut f = vec![String::new(); FIELDS.len()];
    for (i, v) in [(0, "@1"), (1, "1"), (2, "w"), (4, "proj"), (6, "1"), (10, "1"), (11, "1"), (12, "980"), (13, "990"), (14, "1"), (15, "%2"), (17, "zsh"), (19, "0")] {
        f[i] = v.to_string();
    }
    let mut c = f.clone();
    for (i, v) in [(6, "0"), (15, "%1"), (17, "claude")] {
        c[i] = v.to_string();
    }
    let t = tabs(&[c.join("\t"), f.join("\t")]).remove(0);
    assert_eq!((t.claude_any, t.field(17), crate::status::status(&t, 1000).1), (true, "zsh", "busy"), "the row says what the shell does");
    assert_eq!(of(&t, 1000), Some(Idle));
    let mut failed = f.clone();
    failed[11] = "0".into();
    failed[10] = "".into();
    let t = tabs(&[c.join("\t"), failed.join("\t")]).remove(0);
    assert_eq!(crate::status::status(&t, 1000).1, "fail");
    assert_eq!(of(&t, 1000), Some(Idle), "a failed command next to a chat is not a failed chat");
    let t = split(&[("%1", "claude", false), ("%2", "zsh", true)], "waiting", "", "");
    assert_eq!(of(&t, 1000), Some(NeedsYou), "the window's state is the chat's, whichever pane is active");
}

#[test]
fn finished_is_the_windows_and_a_shell_next_to_a_done_chat_sets_it_too() {
    let both = |fin| split(&[("%1", "claude", false), ("%2", "zsh", true)], "done", fin, "");
    assert_eq!((of(&both("1"), 1000), of(&both(""), 1000)), (Some(Done), Some(Idle)), "the option is the window's: whichever pane's command ended out of sight set it");
}

mod marks;
