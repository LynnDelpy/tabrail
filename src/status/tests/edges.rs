//! status.rs: the cases around the table rather than in it -- a record that does not say when it
//! started, the hook as it was before spec-claude-stale-state story 1 (no `@claude_at`), and a tab
//! whose Claude is not running at all.
use super::{show, Facts};

#[test]
fn a_record_that_does_not_say_when_shows_without_a_time() {
    let done = || Facts { claude: "done", took: "2m", ..Default::default() };
    // record.rs gives 0 for a record with no statusUpdatedAt: never an epoch, so never a huge age
    assert_eq!(show(Facts { rec: Some(("busy", 0)), ..done() }), ("⧉ agents".into(), "busy"));
    assert_eq!(show(Facts { rec: Some(("shell", 0)), ..done() }), ("⚙ shell".into(), "busy"));
}

#[test]
fn an_older_hook_without_claude_at_reaches_only_the_done_and_idle_rows() {
    // no @claude_at (the hook before spec-claude-stale-state story 1): nothing to be newer than, so a
    // record cannot touch a working or waiting state
    for state in ["thinking", "writing", "running", "reading", "searching", "delegating", "waiting"] {
        let t = Facts { claude: state, since: "1000", rec: Some(("idle", 990)), ..Default::default() };
        assert_ne!(show(t).0, "◇", "{state}: without @claude_at the record must not override it");
    }
    // but the done and idle rows never needed one, so these do change for a Claude that has not
    // restarted: before this story only a shell record was read, and ⧉ agents is new to such a tab
    let done = || Facts { claude: "done", took: "2m", ..Default::default() };
    assert_eq!(show(Facts { rec: Some(("busy", 760)), ..done() }), ("⧉ agents 4m".into(), "busy"));
    assert_eq!(show(Facts { rec: Some(("shell", 760)), ..done() }), ("⚙ shell 4m".into(), "busy"));
}

#[test]
fn only_while_claude_runs() {
    let zsh = Facts { claude: "done", took: "2m", program: "zsh", ..Default::default() };
    assert_eq!(show(Facts { rec: Some(("busy", 760)), ..zsh }), (String::new(), "dim"));
}
