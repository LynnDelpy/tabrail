//! model.rs: `tabs()` from synthetic `list-panes` lines: one Tab per window, its content panes counted, claude found in any.
use super::{tabs, Tab, FIELDS};

/// One pane's line: window `win` (index), pane `id`, active or not, running `command`, and `flags` (field index, value).
fn pane(win: &str, id: &str, active: bool, command: &str, flags: &[(usize, &str)]) -> String {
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

fn one(lines: &[String]) -> Tab {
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
fn the_active_claude_is_the_record_pane_else_the_first_one() {
    let t = one(&[pane("1", "%1", false, "claude", &[]), pane("1", "%2", true, "claude", &[])]);
    assert_eq!((t.panes, t.record_pane()), (2, "%2"));
    let t = one(&[pane("1", "%1", false, "claude", &[]), pane("1", "%2", false, "claude", &[]), pane("1", "%3", true, "zsh", &[])]);
    assert_eq!((t.panes, t.record_pane()), (3, "%1"));
    let t = one(&[pane("1", "%1", false, "claude-code", &[]), pane("1", "%2", true, "zsh", &[])]);
    assert!(!t.claude_any, "only a command that is claude");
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
    let t = one(&[pane("1", "%1", true, "tabrail", &dash), pane("1", "%2", false, "btop", &dash), pane("1", "%3", false, "tabrail", &dash)]);
    assert_eq!((t.dash, t.panes, t.claude_any), (true, 3, false));
}
