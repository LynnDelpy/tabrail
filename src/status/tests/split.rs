//! status.rs in a split tab: Claude's state shows while claude runs in any content pane, not only the active one (`Tab.claude_any`).
use super::super::status;
use crate::model::{tabs, FIELDS};

/// A window of two panes, the first active, running `first`, the second `second`; @claude `state` (the window's), `now` 1000.
fn two(first: &str, second: &str, state: &str, extra: &[(usize, &str)]) -> (String, &'static str) {
    let line = |id: &str, command: &str, active: &str| {
        let mut f = vec![""; FIELDS.len()];
        for (i, v) in [(1, "1"), (2, "x"), (6, active), (7, state), (8, "700"), (9, "2m"), (15, id), (17, command), (24, "900")] {
            f[i] = v;
        }
        for &(i, v) in extra {
            f[i] = v;
        }
        f.join("\t")
    };
    status(&tabs(&[line("%1", first, "1"), line("%2", second, "0")]).remove(0), 1000)
}

#[test]
fn a_claude_in_the_inactive_pane_gives_the_state_whichever_pane_is_active() {
    assert_eq!(two("zsh", "claude", "waiting", &[]), ("● waits".into(), "wait"));
    assert_eq!(two("claude", "zsh", "waiting", &[]), ("● waits".into(), "wait"));
    assert_eq!(two("zsh", "claude", "done", &[]), ("✓ 2m".into(), "done"));
    assert_eq!(two("vim", "claude", "thinking", &[]), ("… 5m".into(), "busy"));
    assert_eq!(two("zsh", "claude", "failed", &[]), ("✗ 2m".into(), "fail"));
}

#[test]
fn no_claude_in_any_pane_leaves_a_stale_state_unseen_as_before() {
    assert_eq!(two("zsh", "vim", "waiting", &[]), (String::new(), "dim"));
    assert_eq!(two("zsh", "zsh", "failed", &[]), (String::new(), "dim"));
}

#[test]
fn a_claude_state_comes_before_the_active_shells_own_timer() {
    // the shell's long command (⏱) is shadowed by the other pane's claude state, as the status of one pane always put claude first
    assert_eq!(two("make", "claude", "waiting", &[(11, "1"), (12, "100")]), ("● waits".into(), "wait"));
    assert_eq!(two("make", "zsh", "waiting", &[(11, "1"), (12, "100")]), ("⏱ 15m".into(), "busy"));
}

#[test]
fn two_claudes_show_the_one_state_the_window_has() {
    assert_eq!(two("claude", "claude", "waiting", &[]), ("● waits".into(), "wait"));   // the window's, the most urgent Claude's (the hook picks it)
}

