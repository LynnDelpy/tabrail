//! model.rs: `tabs()` from synthetic `list-panes` lines: one Tab per window, its content panes counted, claude found in any.
use super::{tabs, Tab, FIELDS};

mod fields;
mod winner;

/// One pane's line: window `win` (index), pane `id`, active or not, running `command`, and `flags` (field index, value).
pub(super) fn pane(win: &str, id: &str, active: bool, command: &str, flags: &[(usize, &str)]) -> String {
    let mut f = vec![""; FIELDS.len()];
    for (i, v) in [(0, "@w"), (1, win), (2, "work"), (3, "1"), (6, if active { "1" } else { "0" }), (15, id), (17, command),
                   (18, "/tmp"), (19, "0"), (20, "host")] {
        f[i] = v;
    }
    for &(i, v) in flags {
        f[i] = v;
    }
    f.join("\t")
}

pub(super) fn one(lines: &[String]) -> Tab {
    let mut t = tabs(lines);
    assert_eq!(t.len(), 1);
    t.remove(0)
}

#[test]
fn a_window_of_one_pane_counts_one_and_a_claude_there_is_any() {
    let t = one(&[pane("1", "%1", true, "zsh", &[])]);
    assert_eq!((t.panes, t.claude_any, t.record_pane()), (1, false, "%1"));
    let t = one(&[pane("1", "%1", true, "claude", &[])]);
    assert_eq!((t.panes, t.claude_any, t.record_pane()), (1, true, "%1"));
}

#[test]
fn two_shells_are_two_panes_and_the_row_stays_one() {
    let t = tabs(&[pane("1", "%1", false, "zsh", &[]), pane("1", "%2", true, "zsh", &[])]);
    assert_eq!(t.len(), 1);
    assert_eq!((t[0].panes, t[0].claude_any, t[0].pane()), (2, false, "%2"));   // the fields are the active pane's
}

#[test]
fn claude_in_the_inactive_pane_is_found_whichever_line_comes_first() {
    let (shell, claude) = (pane("1", "%1", true, "zsh", &[]), pane("1", "%2", false, "claude", &[]));
    for lines in [[shell.clone(), claude.clone()], [claude, shell]] {   // the active line replaces the Tab when it comes second
        let t = one(&lines);
        assert_eq!((t.panes, t.claude_any, t.pane(), t.record_pane()), (2, true, "%1", "%2"));
        assert_eq!((t.name.as_str(), t.program.as_str()), ("work", ""));   // name and program: the active shell's
    }
}

#[test]
fn the_record_pane_is_the_only_one_that_runs_claude_and_none_for_two_without_a_flag() {
    let t = one(&[pane("1", "%1", false, "claude", &[]), pane("1", "%2", true, "zsh", &[])]);
    assert_eq!((t.panes, t.record_pane()), (2, "%1"));
    let t = one(&[pane("1", "%1", false, "claude", &[]), pane("1", "%2", true, "claude", &[])]);
    assert_eq!((t.claude_any, t.record_pane()), (true, ""), "two claudes: the window's @claude* are the winner's, no record fits one of them");
    let t = one(&[pane("1", "%1", false, "claude-code", &[]), pane("1", "%2", true, "zsh", &[])]);
    assert!(!t.claude_any, "only a command that is claude");
}

#[test]
fn progress_is_the_active_panes_whichever_line_comes_first() {
    let report = [(27, "1;42;0")];
    let (idle, busy) = (pane("1", "%1", false, "zsh", &report), pane("1", "%2", true, "zsh", &[]));
    assert!(one(&[idle.clone(), busy.clone()]).progress.is_none() && one(&[busy, idle]).progress.is_none(), "an inactive pane's report is not shown");
    let (idle, busy) = (pane("1", "%1", false, "zsh", &[]), pane("1", "%2", true, "zsh", &report));
    assert!(one(&[idle.clone(), busy.clone()]).progress.is_some() && one(&[busy, idle]).progress.is_some());
}

#[test]
fn a_sidebar_a_reader_a_slot_and_a_corner_are_never_counted() {
    let mut lines = vec![pane("1", "%1", true, "zsh", &[])];
    for (i, flag) in [(5, "1"), (21, "1"), (22, "1"), (23, "1")] {
        lines.push(pane("1", "%9", false, "claude", &[(i, flag)]));
    }
    lines.push("short\tline".into());
    let t = one(&lines);
    assert_eq!((t.panes, t.claude_any), (1, false));
    assert!(tabs(&lines[1..2]).is_empty(), "a window of a sidebar alone is no tab");
}

#[test]
fn windows_count_apart_whatever_the_order_of_their_lines() {
    let t = tabs(&[pane("2", "%4", true, "claude", &[]), pane("1", "%1", true, "zsh", &[]), pane("2", "%5", false, "zsh", &[]),
                   pane("1", "%2", false, "zsh", &[]), pane("1", "%3", false, "zsh", &[])]);
    let seen: Vec<_> = t.iter().map(|t| (t.panes, t.claude_any)).collect();
    assert_eq!(seen, [(3, false), (2, true)]);
}

#[test]
fn the_dashboards_panels_are_panes_of_a_pinned_tab() {
    let dash = [(26, "1")];
    let t = one(&[pane("1", "%1", true, "tabrail", &dash), pane("1", "%2", false, "htop", &dash), pane("1", "%3", false, "tabrail", &dash)]);
    assert_eq!((t.dash, t.panes, t.claude_any), (true, 3, false));
}
