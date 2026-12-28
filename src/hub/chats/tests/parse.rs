//! chats.rs: a subscription line as a window, the table of windows and the subscription's own text.
use super::*;

#[test]
fn a_line_is_a_window_by_its_fields_the_name_last() {
    let got = parse(&line("@12", "@12|1|waiting|w|q|1|my|odd name")).expect("whole");
    assert_eq!(got, Seen { window: "@12".into(), view: true, claude: "waiting".into(), wait: true, quiet: true, finished: true, name: "my|odd name".into() });
    let plain = parse(&line("@3", "@3|0|||||proj")).expect("a plain tab");
    assert_eq!((plain.view, plain.claude.as_str(), plain.wait, plain.quiet, plain.finished, plain.name.as_str()), (false, "", false, false, false, "proj"));
    let flags = |value: &str| parse(&line("@4", value)).map(|s| (s.wait, s.quiet, s.finished)).expect("whole");
    assert_eq!(flags("@4|0|idle|w|||n"), (true, false, false), "a refusal's mark alone");
    assert_eq!(flags("@4|0|idle||q||n"), (false, true, false), "the done switch alone");
    assert_eq!(flags("@4|0|idle|||1|n"), (false, false, true), "the mark alone");
    assert_eq!(flags("@4|0|idle|ww|qq||n"), (true, true, false), "two panes with a mark or a switch each: the loop says it twice, still set");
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
    assert!(cmd.contains("#{!:#{client_control_mode}},#{==:#{client_session},#{session_name}}") && !cmd.contains("VIEW") && !cmd.contains("session_id"), "{cmd}");
    assert_eq!(cmd.matches('{').count(), cmd.matches('}').count(), "{cmd}");
    assert!(cmd.contains("#{m/r:^[a-z]*$,#{@claude}}") && cmd.contains("#{?#{==:#{@finished},1},1,}"), "a value is let through only as a word or a 1: {cmd}");
    assert!(cmd.contains("#{P:#{?#{m/r:") && cmd.contains(",#{@gate_wait}},w,}}") && cmd.contains("#{P:#{?#{==:#{@notify_done},off},q,}}"), "the two pane options are read by a loop over the window's panes, never at the window, which reads its active pane's alone: {cmd}");
    let at = |needle: &str| cmd.find(needle).unwrap_or_else(|| panic!("{needle} in {cmd}"));
    assert!(at("#{window_id}") < at("#{window_active}") && at("#{window_active}") < at("#{@claude}") && at("#{@claude}") < at("@gate_wait") && at("@gate_wait") < at("@notify_done") && at("@notify_done") < at("#{@finished}") && at("#{@finished}") < at("#{window_name}"));
}

#[test]
fn the_table_of_windows_is_bounded_and_starts_again_past_the_limit() {
    let mut c = Chats::default();
    for n in 0..LIMIT {
        c.apply(&line(&format!("@{n}"), &format!("@{n}|0|thinking||||a")));
    }
    assert_eq!(c.seen.len(), LIMIT);
    let (_, ch) = c.apply(&line("@0", "@0|0|waiting||||a")).expect("line");
    assert_eq!((ch, c.seen.len()), (Change::default(), 1), "the table started again: a first sighting, no note");
    assert_eq!(c.apply(&line("@0", "@0|0|thinking||||a")).expect("line").1, Change::default());
    assert_eq!(c.apply(&line("@0", "@0|0|waiting||||a")).expect("line").1.note, Some(Kind::Needs), "and it works as before");
}
