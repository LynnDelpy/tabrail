//! session.rs: that letting claude go leaves nothing behind. The stopped process's Exit is dropped
//! with its generation, so it neither reads as a crash nor forgets a conversation it had not named
//! yet -- which no test against the fake claude can reach, since that names a session at init as
//! claude does. No claude is started here: start() would spawn a process.
use super::Session;
use crate::stream::Out;
use std::sync::mpsc;

/// A Session with a conversation of its own, as if claude had been running as generation 1.
fn session(named: bool) -> Session {
    let (tx, rx) = mpsc::channel();
    std::mem::forget(rx); // the Session keeps the sender; nothing here reads the events
    let mut s = Session::new(vec!["--model".into(), "m".into()], tx);
    (s.id, s.gen, s.named) = ("sid-1".into(), 1, named);
    s
}

#[test]
fn a_stop_drops_the_exit_of_the_process_it_let_go() {
    for named in [false, true] {
        let mut s = session(named);
        s.stop();
        assert!(s.heard(1, Out::Exit(String::new())).is_none(), "named {named}: its Exit is dropped");
        assert_eq!(s.id, "sid-1", "named {named}: the conversation is not forgotten");
        assert!(!s.new, "named {named}: the next question resumes it, never a new conversation");
        assert!(s.ended, "named {named}: and the next question knows to start claude again");
    }
}

#[test]
fn a_crash_still_forgets_a_conversation_that_was_never_named() {
    let mut s = session(false);
    assert!(s.heard(1, Out::Exit("boom".into())).is_some(), "not a stop of ours: the chat hears it");
    assert_eq!(s.id, "", "it ended before naming a session: that conversation cannot be resumed");
    assert!(s.new);
}
