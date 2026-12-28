use super::*;

fn s(claude: &str) -> Seen {
    Seen { window: "@1".into(), view: false, claude: claude.into(), wait: false, quiet: false, finished: false, name: "proj".into() }
}
fn with(mut s: Seen, f: impl FnOnce(&mut Seen)) -> Seen {
    f(&mut s);
    s
}
fn note(old: &Seen, new: &Seen) -> Option<Kind> {
    change(Some(old), new).note
}
fn line(window: &str, value: &str) -> String { format!("%subscription-changed tabrail-chat $0 {window} 1 - : {value}") }

#[test]
fn a_chat_that_starts_waiting_needs_you_once_until_it_leaves_waiting() {
    assert_eq!(note(&s("thinking"), &s("waiting")), Some(Kind::Needs));
    assert_eq!(note(&s("waiting"), &s("waiting")), None);
    assert_eq!(note(&s(""), &s("waiting")), Some(Kind::Needs));
}

#[test]
fn a_refusals_mark_needs_you_unless_the_chat_waits_already() {
    let blocked = with(s("idle"), |v| v.wait = true);
    assert_eq!(note(&s("idle"), &blocked), Some(Kind::Needs));
    assert_eq!(note(&blocked, &blocked), None, "the mark staying is no change");
    assert_eq!(note(&s("waiting"), &with(s("waiting"), |v| v.wait = true)), None, "a blocked push while it waits adds none");
    assert_eq!(note(&with(s("idle"), |v| v.wait = true), &with(s("waiting"), |v| v.wait = true)), None, "the mark was needs you already");
}

#[test]
fn done_is_told_once_and_marked_unless_the_done_switch_is_off_or_something_needs_you() {
    let done = change(Some(&s("thinking")), &s("done"));
    assert_eq!(done, Change { note: Some(Kind::Done), mark: true, clear: false });
    assert_eq!(change(Some(&s("done")), &s("done")), Change::default(), "done again is no change");
    for (from, to) in [("thinking", "failed"), ("waiting", "failed"), ("thinking", "idle"), ("idle", "thinking"), ("done", "failed")] {
        assert_eq!(change(Some(&s(from)), &s(to)), Change::default(), "{from} to {to}: failed, idle and working tell nothing");
    }
    let quiet = change(Some(&s("thinking")), &with(s("done"), |v| v.quiet = true));
    assert_eq!((quiet.note, quiet.mark), (None, true), "the switch silences the note, the Done mark stays");
    let stale = |claude: &str| with(s(claude), |v| v.wait = true);
    let held = change(Some(&stale("thinking")), &stale("done"));
    assert_eq!((held.note, held.mark), (None, true), "a refusal's mark that was there already: done says nothing, the Done mark is written");
    let blocked = change(Some(&s("thinking")), &with(s("done"), |v| v.wait = true));
    assert_eq!((blocked.note, blocked.mark), (Some(Kind::Needs), true), "a refusal's mark needs you more than done");
    assert_eq!(change(Some(&s("thinking")), &with(s("done"), |v| v.finished = true)).mark, false, "nothing to write where it is set");
}

#[test]
fn the_window_in_view_and_the_first_sighting_tell_nothing() {
    let shown = |v: &mut Seen| v.view = true;
    assert_eq!(change(Some(&s("thinking")), &with(s("waiting"), shown)), Change::default());
    assert_eq!(change(Some(&s("thinking")), &with(s("done"), shown)), Change::default(), "a done chat in view is not marked");
    assert_eq!(change(None, &s("waiting")), Change::default());
    assert_eq!(change(None, &s("done")), Change::default());
    assert_eq!(change(None, &with(s(""), |v| v.wait = true)), Change::default());
}

#[test]
fn finished_is_cleared_for_a_chat_in_view_and_never_for_a_plain_tab() {
    let seen = |claude: &str, view: bool, finished: bool| with(s(claude), |v| (v.view, v.finished) = (view, finished));
    assert!(change(Some(&seen("done", false, true)), &seen("done", true, true)).clear, "next-window brought it into view");
    assert!(change(None, &seen("done", true, true)).clear, "at the hub's start too");
    assert!(!change(Some(&seen("done", true, true)), &seen("done", false, true)).clear, "not in view");
    assert!(!change(Some(&seen("", false, true)), &seen("", true, true)).clear, "a tab with no chat keeps the shell hook's mark");
    assert!(!change(Some(&seen("done", true, false)), &seen("done", true, false)).clear, "nothing to clear");
}

mod parse;
