//! chats.rs: a subscription line as a window, the table of windows and the subscription's own text.
use super::*;

#[test]
fn a_line_is_a_window_by_its_fields_the_name_last() {
    let got = parse(&line("@12", "@12|1|done|w|q|1|my|odd name")).expect("whole");
    assert_eq!(got, Seen { window: "@12".into(), view: true, claude: "done".into(), wait: true, quiet: true, finished: true, name: "my|odd name".into() });
    let chat = parse(&line("@3", "@3|0|x||||proj")).expect("a chat in another state");
    assert_eq!((chat.view, chat.claude.as_str(), chat.wait, chat.quiet, chat.finished, chat.name.as_str()), (false, "x", false, false, false, "proj"));
    let plain = parse(&line("@3", "@3|0|||||")).expect("a window with no chat: the format gives no more");
    assert_eq!((plain.claude.as_str(), plain.wait, plain.finished, plain.name.as_str()), ("", false, false, ""));
    let flags = |value: &str| parse(&line("@4", value)).map(|s| (s.wait, s.quiet, s.finished)).expect("whole");
    assert_eq!(flags("@4|0|x|w|||n"), (true, false, false), "a refusal's mark alone");
    assert_eq!(flags("@4|0|done||q||n"), (false, true, false), "the done switch alone");
    assert_eq!(flags("@4|0|x|||1|n"), (false, false, true), "the mark alone");
    assert_eq!(flags("@4|0|done|ww|qq||n"), (true, true, false), "two panes with a mark or a switch each: the loop says it twice, still set");
    for bad in ["@3|0|a|b|c|d", "x3|0|||||n", "@|0|||||n", "@3x|0|||||n", ""] {
        assert_eq!(parse(&line("@3", bad)), None, "{bad}");
    }
    assert_eq!(parse("%subscription-changed other $0 @3 1 - : @3|0|||||n"), None, "another subscription");
    assert_eq!(parse("%subscription-changed tabrail-chat $0 @3 1 - @3|0|||||n"), None, "no separator");
}

#[test]
fn chats_remember_each_window_and_tell_the_change_once() {
    let mut c = Chats::default();
    let (_, first) = c.apply(&line("@1", "@1|0|x||||a")).expect("line");
    assert_eq!(first, Change::default());
    let (seen, next) = c.apply(&line("@1", "@1|0|waiting||||a")).expect("line");
    assert_eq!((next.note, seen.name.as_str()), (Some(Kind::Needs), "a"));
    assert_eq!(c.apply(&line("@2", "@2|0|waiting||||b")).expect("line").1, Change::default(), "another window's first sighting");
    assert_eq!(c.apply(&line("@1", "@1|0|waiting||||a2")).expect("line").1, Change::default(), "a rename is no change");
}

#[test]
fn the_subscription_is_one_balanced_format_with_its_cheap_tests_first_in_the_order_parse_reads() {
    let cmd = subscribe();
    assert!(cmd.starts_with("refresh-client -B 'tabrail-chat:@*:#{?#{@claude},#{window_id}|#{?#{window_active},") && cmd.ends_with("|#{window_name},#{window_id}|0|||||}'"), "a window with no chat is its id and zeros, after one lookup: {cmd}");
    for token in ["VIEW", "CLAUDE", "WAIT", "QUIET", "session_id"] {
        assert!(!cmd.contains(token), "{token} in {cmd}");
    }
    assert_eq!(cmd.matches('{').count(), cmd.matches('}').count(), "{cmd}");
    assert!(cmd.contains("#{?#{window_active},#{?#{!=:#{L:") && cmd.contains("#{!:#{client_control_mode}},#{==:#{client_session},#{session_name}}"), "only the current window asks the clients, and not the control ones: {cmd}");
    assert!(cmd.contains("#{?#{==:#{@claude},waiting},waiting,#{?#{==:#{@claude},done},done,x}}"), "the state is compared, three words: {cmd}");
    assert_eq!(cmd.matches("#{@claude}").count(), cmd.matches("#{==:#{@claude},").count() + cmd.matches("#{?#{@claude},").count(), "never a raw state in the line (a newline would end it): {cmd}");
    assert!(cmd.contains("#{P:#{?#{@gate_wait},#{?#{m/r:") && cmd.contains(",#{@gate_wait}},w,},}}"), "a pane's mark is read by a loop over the panes (the window reads its active pane's alone), the regex only for a pane that has one: {cmd}");
    assert!(cmd.contains("#{?#{==:#{@claude},done},#{P:#{?#{==:#{@notify_done},off},q,}},}"), "the done switch by a loop, asked of a chat that is done: {cmd}");
    assert!(cmd.contains("#{?#{==:#{@finished},1},1,}"), "{cmd}");
    let at = |needle: &str| cmd.find(needle).unwrap_or_else(|| panic!("{needle} in {cmd}"));
    let order = ["#{window_id}|", "#{window_active}", "#{==:#{@claude},waiting}", "#{?#{@gate_wait}", "#{@notify_done}", "#{@finished}", "|#{window_name}"];
    assert!(order.windows(2).all(|w| at(w[0]) < at(w[1])), "the chat's fields in the order parse reads: {cmd}");
}

#[test]
fn the_table_of_windows_is_bounded_and_starts_again_past_the_limit() {
    let mut c = Chats::default();
    for n in 0..LIMIT {
        c.apply(&line(&format!("@{n}"), &format!("@{n}|0|x||||a")));
    }
    assert_eq!(c.seen.len(), LIMIT);
    let (_, ch) = c.apply(&line("@0", "@0|0|waiting||||a")).expect("line");
    assert_eq!((ch, c.seen.len()), (Change::default(), 1), "the table started again: a first sighting, no note");
    assert_eq!(c.apply(&line("@0", "@0|0|x||||a")).expect("line").1, Change::default());
    assert_eq!(c.apply(&line("@0", "@0|0|waiting||||a")).expect("line").1.note, Some(Kind::Needs), "and it works as before");
}
