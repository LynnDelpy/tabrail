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
    let quiet = change(Some(&s("thinking")), &with(s("done"), |v| v.quiet = true));
    assert_eq!((quiet.note, quiet.mark), (None, true), "the switch silences the note, the Done mark stays");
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

#[test]
fn a_line_is_a_window_by_its_fields_the_name_last() {
    let got = parse(&line("@12", "@12|1|waiting|w|q|1|my|odd name")).expect("whole");
    assert_eq!(got, Seen { window: "@12".into(), view: true, claude: "waiting".into(), wait: true, quiet: true, finished: true, name: "my|odd name".into() });
    let plain = parse(&line("@3", "@3|0|||||proj")).expect("a plain tab");
    assert_eq!((plain.view, plain.claude.as_str(), plain.wait, plain.quiet, plain.finished, plain.name.as_str()), (false, "", false, false, false, "proj"));
    for bad in ["@3|0|a|b|c|d", "x3|0|||||n", "@|0|||||n", "@3x|0|||||n", ""] {
        assert_eq!(parse(&line("@3", bad)), None, "{bad}");
    }
    assert_eq!(parse("%subscription-changed other $0 @3 1 - : @3|0|||||n"), None, "another subscription");
    assert_eq!(parse("%subscription-changed tabrail-chat $0 @3 1 - @3|0|||||n"), None, "no separator");
}

#[test]
fn chats_remember_each_window_and_tell_the_change_once() {
    let mut c = Chats::default();
    let (_, first) = c.apply(&line("@1", "@1|0|thinking||||a")).expect("line");
    assert_eq!(first, Change::default());
    let (seen, next) = c.apply(&line("@1", "@1|0|waiting||||a")).expect("line");
    assert_eq!((next.note, seen.name.as_str()), (Some(Kind::Needs), "a"));
    assert_eq!(c.apply(&line("@2", "@2|0|waiting||||b")).expect("line").1, Change::default(), "another window's first sighting");
    assert_eq!(c.apply(&line("@1", "@1|0|waiting||||a2")).expect("line").1, Change::default(), "a rename is no change");
}

#[test]
fn the_subscription_is_one_balanced_format_in_the_order_parse_reads() {
    let cmd = subscribe();
    assert!(cmd.starts_with("refresh-client -B 'tabrail-chat:@*:#{window_id}|") && cmd.ends_with("|#{window_name}'"), "{cmd}");
    assert!(cmd.contains("#{==:#{client_session},#{session_name}}") && !cmd.contains("VIEW") && !cmd.contains("session_id"), "{cmd}");
    assert_eq!(cmd.matches('{').count(), cmd.matches('}').count(), "{cmd}");
    let at = |needle: &str| cmd.find(needle).unwrap_or_else(|| panic!("{needle} in {cmd}"));
    assert!(at("#{window_id}") < at("#{window_active}") && at("#{window_active}") < at("#{@claude}") && at("#{@claude}") < at("@gate_wait") && at("@gate_wait") < at("@notify_done") && at("@notify_done") < at("#{@finished}") && at("#{@finished}") < at("#{window_name}"));
}
