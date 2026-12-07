//! shell.rs: which panes show a Claude with a background shell running, from records as Claude writes them.
use super::parse;
use std::collections::HashMap;

fn shells(records: &[&str]) -> HashMap<String, i64> {
    parse(&records.iter().map(|r| r.to_string()).collect::<Vec<_>>())
}

#[test]
fn a_tabs_own_claude() {
    let own = r#"{"pid":1,"kind":"interactive","tmux":"8:@5.%12","name":"dev-1","status":"shell","statusUpdatedAt":1796631833173}"#;
    assert_eq!(shells(&[own]), HashMap::from([("%12".into(), 1796631833)]));
    for status in ["idle", "busy", "waiting"] {
        assert!(shells(&[&own.replace("\"shell\"", &format!("\"{status}\""))]).is_empty(), "{status}");
    }
}

#[test]
fn the_background_session_a_tab_shows() {
    let viewer = r#"{"pid":2,"kind":"interactive","tmux":"8:@69.%209","status":"busy","parkedJobId":"6e6855fa"}"#;
    let bg = r#"{"pid":3,"sessionId":"6e6855fa-a9","kind":"bg","jobId":"6e6855fa","status":"shell","statusUpdatedAt":5000}"#;
    assert_eq!(shells(&[viewer, bg]), HashMap::from([("%209".into(), 5)]));
    assert_eq!(shells(&[bg, viewer]), HashMap::from([("%209".into(), 5)])); // any order
    assert!(shells(&[bg]).is_empty(), "no tab shows it");
    assert!(shells(&[viewer]).is_empty(), "its job ended: the viewer's own stale status does not count");
    assert!(shells(&[viewer, &bg.replace("\"shell\"", "\"idle\"")]).is_empty());
}

#[test]
fn odd_records() {
    let no_time = r#"{"tmux":"8:@1.%1","status":"shell"}"#;
    assert_eq!(shells(&[no_time]), HashMap::from([("%1".into(), 0)]));
    let quoted = r#"{"tmux":"8:@1.%1","name":"says \"status\":\"shell\"","status":"idle"}"#;
    assert!(shells(&[quoted]).is_empty(), "a key inside another string");
    assert!(shells(&[r#"{"tmux":"8:@1.%1","status":"sh"#, "", "not json"]).is_empty(), "cut off or garbage");
}

#[test]
fn the_tabs_status() {
    use crate::model::{status, tabs, FIELDS};
    let tab = |claude: &str, program: &str, shell: Option<i64>| {
        let mut f = vec![""; FIELDS.len()];
        for (i, v) in [(1, "1"), (2, "x"), (6, "1"), (7, claude), (9, "2m"), (15, "%1"), (17, program)] {
            f[i] = v;
        }
        let mut t = tabs(&[f.join("\t")]).remove(0);
        t.shell = shell;
        status(&t, 1000).0
    };
    assert_eq!(tab("done", "claude", None), "✓ 2m");
    assert_eq!(tab("done", "claude", Some(760)), "⚙ shell 4m");
    assert_eq!(tab("idle", "claude", Some(0)), "⚙ shell"); // no time in the record
    assert_eq!(tab("waiting", "claude", Some(760)), "● waits"); // a question wins
    assert_eq!(tab("reading", "claude", Some(760)), "◎ 0s"); // so does a turn
    assert_eq!(tab("done", "zsh", Some(760)), ""); // only while claude runs
}
