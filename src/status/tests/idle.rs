//! An idle Claude in a pane that is not active gives way, on the sidebar row only, to what the active pane shows.
use super::super::{row_status, status};
use crate::model::{tabs, Tab, FIELDS};

/// Two panes, the first active, running `first`, the second claude; @claude `state`, `now` 1000; `extra` fields of both lines.
fn tab(first: &str, state: &str, extra: &[(usize, &str)]) -> Tab {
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
    tabs(&[line("%1", first, "1"), line("%2", "claude", "0")]).remove(0)
}

const TIMER: &[(usize, &str)] = &[(11, "1"), (12, "100")];

#[test]
fn idle_gives_way_to_the_active_shells_timer_mark_or_failure() {
    let t = tab("make", "idle", TIMER);
    assert_eq!((row_status(&t, 1000), status(&t, 1000)), (("⏱ 15m".into(), "busy"), ("◇".into(), "dim")));
    assert_eq!(row_status(&tab("make", "idle", &[(10, "1")]), 1000), ("✓".into(), "done"));
    assert_eq!(row_status(&tab("make", "idle", &[(13, "1"), (14, "2")]), 1000), ("✗ 2".into(), "fail"));
    assert_eq!(row_status(&tab("make", "idle", &[(11, "1"), (12, "999")]), 1000), ("◇".into(), "dim"), "under 3 s: nothing yet");
}

#[test]
fn an_idle_claude_stays_where_the_shell_has_nothing_to_show_or_the_claude_is_active() {
    assert_eq!(row_status(&tab("zsh", "idle", &[]), 1000), ("◇".into(), "dim"));
    assert_eq!(row_status(&tab("claude", "idle", TIMER), 1000), ("◇".into(), "dim"));
}

#[test]
fn a_record_that_says_agents_run_keeps_the_claudes_idle_row() {
    let mut t = tab("make", "idle", TIMER);
    t.record = Some(("busy".into(), 0));
    assert_eq!(row_status(&t, 1000), ("⧉ agents".into(), "busy"));
}

#[test]
fn only_an_idle_state_gives_way_not_a_working_one_the_record_calls_idle() {
    let mut t = tab("make", "thinking", TIMER);
    t.record = Some(("idle".into(), 950));   // Esc while it streamed: the turn ended without a hook
    assert_eq!((row_status(&t, 1000), status(&t, 1000)), (("◇".into(), "dim"), ("◇".into(), "dim")));
}

#[test]
fn the_row_and_the_agents_panel_differ_in_exactly_one_case() {
    let shells: [&[(usize, &str)]; 3] = [&[], TIMER, &[(10, "1"), (13, "1"), (14, "2")]];
    for state in ["waiting", "failed", "done", "thinking", "writing", "running", "reading", "searching", "delegating", "idle", ""] {
        for extra in shells {
            let t = tab("make", state, extra);
            let differ = row_status(&t, 1000) != status(&t, 1000);
            assert_eq!(differ, state == "idle" && !extra.is_empty(), "{state} {extra:?}");
        }
    }
}
