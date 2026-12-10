//! status.rs: the "Sidebar override" table of spec-claude-stale-state's state-rules.md, one test per
//! row of the story's I/O matrix. Now is 1000 throughout, as the matrix says, and a record's time is
//! in seconds (record.rs divides the milliseconds Claude writes).
use super::status;
use crate::model::{tabs, FIELDS};

/// The fields the rules read. By default claude runs the tab, nothing is set and there is no record.
struct Facts {
    claude: &'static str,
    at: &'static str,    // @claude_at: when the hook wrote that state
    took: &'static str,
    since: &'static str,
    program: &'static str,
    rec: Option<(&'static str, i64)>,
}

impl Default for Facts {   // claude runs the tab, nothing is set and there is no record
    fn default() -> Self { Facts { claude: "", at: "", took: "", since: "", program: "claude", rec: None } }
}

fn show(t: Facts) -> (String, &'static str) {
    let mut f = vec![""; FIELDS.len()];
    for (i, v) in [(1, "1"), (2, "x"), (6, "1"), (15, "%1"), (7, t.claude), (8, t.since),
                   (9, t.took), (17, t.program), (24, t.at)] { f[i] = v; }
    let mut tab = tabs(&[f.join("\t")]).remove(0);
    tab.record = t.rec.map(|(s, rt)| (s.to_string(), rt));
    status(&tab, 1000)
}

/// thinking, @claude_at 900, @claude_since 700: the state a turn leaves while it streams.
fn streaming() -> Facts {
    Facts { claude: "thinking", at: "900", since: "700", ..Default::default() }
}

#[test]
fn esc_while_it_streamed_leaves_the_record_to_say_so() {
    assert_eq!(show(Facts { rec: Some(("idle", 990)), ..streaming() }), ("◇".into(), "dim"));
    // under 3 s old: that is the turn being reported, not an ending; it reads as before until 1001
    assert_eq!(show(Facts { rec: Some(("idle", 998)), ..streaming() }), ("… 5m".into(), "busy"));
}

#[test]
fn a_record_that_is_not_newer_than_the_state_changes_nothing() {
    assert_eq!(show(Facts { rec: Some(("idle", 800)), ..streaming() }), ("… 5m".into(), "busy"));
    for at in ["", "not a number"] {   // unset or unreadable: the record has nothing to be newer than
        assert_eq!(show(Facts { at, rec: Some(("idle", 990)), ..streaming() }), ("… 5m".into(), "busy"));
    }
    assert_eq!(show(streaming()), ("… 5m".into(), "busy"), "no record for the pane at all");
}

#[test]
fn a_prompt_escaped_answered_or_still_waiting() {
    let waits = || Facts { claude: "waiting", at: "900", since: "700", ..Default::default() };
    assert_eq!(show(Facts { rec: Some(("idle", 990)), ..waits() }), ("◇".into(), "dim"));
    assert_eq!(show(Facts { rec: Some(("busy", 990)), ..waits() }), ("… 5m".into(), "busy"));
    assert_eq!(show(Facts { rec: Some(("waiting", 990)), ..waits() }), ("● waits".into(), "wait"));
}

#[test]
fn agents_it_left_running_after_the_turn() {
    let done = || Facts { claude: "done", took: "2m", ..Default::default() };
    assert_eq!(show(Facts { rec: Some(("busy", 760)), ..done() }), ("⧉ agents 4m".into(), "busy"));
    assert_eq!(show(Facts { rec: Some(("busy", 999)), ..done() }), ("✓ 2m".into(), "done"), "1 s old");
}

#[test]
fn a_background_shell_outliving_the_turn() {   // PR #54, and the one row that needs no @claude_at
    let done = || Facts { claude: "done", took: "2m", ..Default::default() };
    assert_eq!(show(Facts { rec: Some(("shell", 760)), ..done() }), ("⚙ shell 4m".into(), "busy"));
    assert_eq!(show(Facts { rec: Some(("shell", 0)), ..done() }), ("⚙ shell".into(), "busy"), "no time");
    let idle = Facts { claude: "idle", rec: Some(("shell", 760)), ..Default::default() };
    assert_eq!(show(idle), ("⚙ shell 4m".into(), "busy"));
    // and the turn that ended without a hook: still working as far as @claude knows, shell running now
    let ran = Facts { claude: "running", at: "900", since: "700", ..Default::default() };
    assert_eq!(show(Facts { rec: Some(("shell", 990)), ..ran }), ("⚙ shell 10s".into(), "busy"));
}

#[test]
fn a_failed_turn_is_never_overridden() {
    let failed = || Facts { claude: "failed", took: "3m0s", at: "900", ..Default::default() };
    assert_eq!(show(Facts { rec: Some(("busy", 990)), ..failed() }), ("✗ 3m0s".into(), "fail"));
    assert_eq!(show(Facts { rec: Some(("idle", 990)), ..failed() }), ("✗ 3m0s".into(), "fail"));
    assert_eq!(show(failed()), ("✗ 3m0s".into(), "fail"), "and with no record either");
}

#[test]
fn only_while_claude_runs() {
    let zsh = Facts { claude: "done", took: "2m", program: "zsh", ..Default::default() };
    assert_eq!(show(Facts { rec: Some(("busy", 760)), ..zsh }), (String::new(), "dim"));
}

#[test]
fn an_older_hook_that_writes_no_claude_at_keeps_the_rules_it_had() {
    for state in ["thinking", "writing", "running", "reading", "searching", "delegating", "waiting"] {
        let t = Facts { claude: state, since: "1000", rec: Some(("idle", 990)), ..Default::default() };
        assert_ne!(show(t).0, "◇", "{state}: without @claude_at the record must not override it");
    }
}
