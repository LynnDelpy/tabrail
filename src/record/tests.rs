//! record.rs: which pane shows which Claude, and what its record says, from records as Claude writes them.
use super::parse;
use std::collections::HashMap;

fn records(rs: &[&str]) -> HashMap<String, (String, i64)> {
    parse(&rs.iter().map(|r| r.to_string()).collect::<Vec<_>>())
}

fn one(pane: &str, status: &str, at: i64) -> HashMap<String, (String, i64)> {
    HashMap::from([(pane.into(), (status.into(), at))])
}

#[test]
fn a_tabs_own_claude() {
    let own = r#"{"pid":1,"kind":"interactive","tmux":"8:@5.%12","name":"dev-1","status":"shell","statusUpdatedAt":1796631833173}"#;
    assert_eq!(records(&[own]), one("%12", "shell", 1796631833));
    for status in ["idle", "busy", "waiting"] {   // every status now, not only shell
        let r = own.replace("\"shell\"", &format!("\"{status}\""));
        assert_eq!(records(&[&r]), one("%12", status, 1796631833), "{status}");
    }
}

#[test]
fn a_status_the_rules_do_not_know_is_no_record() {
    let own = r#"{"tmux":"8:@5.%12","status":"compacting","statusUpdatedAt":5000}"#;
    assert!(records(&[own]).is_empty(), "a status nothing here agreed on");
    assert!(records(&[r#"{"tmux":"8:@5.%12","statusUpdatedAt":5000}"#]).is_empty(), "no status at all");
}

#[test]
fn the_background_session_a_tab_shows() {
    let viewer = r#"{"pid":2,"kind":"interactive","tmux":"8:@69.%209","status":"busy","parkedJobId":"6e6855fa"}"#;
    let bg = r#"{"pid":3,"sessionId":"6e6855fa-a9","kind":"bg","jobId":"6e6855fa","status":"shell","statusUpdatedAt":5000}"#;
    assert_eq!(records(&[viewer, bg]), one("%209", "shell", 5));
    assert_eq!(records(&[bg, viewer]), one("%209", "shell", 5)); // any order
    assert!(records(&[bg]).is_empty(), "no tab shows it");
    assert!(records(&[viewer]).is_empty(), "its job ended: the viewer's own stale status does not count");
    assert_eq!(records(&[viewer, &bg.replace("\"shell\"", "\"idle\"")]), one("%209", "idle", 5));
}

#[test]
fn odd_records() {
    let no_time = r#"{"tmux":"8:@1.%1","status":"shell"}"#;
    assert_eq!(records(&[no_time]), one("%1", "shell", 0));
    let quoted = r#"{"tmux":"8:@1.%1","name":"says \"status\":\"shell\"","status":"idle"}"#;
    assert_eq!(records(&[quoted]), one("%1", "idle", 0), "a key inside another string never matches");
    assert!(records(&[r#"{"tmux":"8:@1.%1","status":"sh"#, "", "not json"]).is_empty(), "cut off or garbage");
}
