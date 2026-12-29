use super::*;
use std::io::Cursor;
use std::sync::mpsc::channel;

/// What the reader makes of a stream of tmux's lines, one string per `Up`: `r:` a reply's lines, `n:` a notification, `c:` a command, `gone`.
fn run_on(stream: &[u8]) -> Vec<String> {
    let (tx, rx) = channel();
    read(Cursor::new(stream.to_vec()), tx, Arc::new(Mutex::new(Watch::default())));
    rx.try_iter().map(|up| match up {
        Up::Tmux(Event::Reply(l)) => format!("r:{}", l.join("|")),
        Up::Tmux(Event::Note(n)) => format!("n:{n}"),
        Up::Tmux(Event::Gone) => "gone".to_string(),
        Up::Tmux(_) => "other".to_string(),
        Up::Cmd(c) => format!("c:{c}"),
        Up::Chat(c) => format!("chat:{c}"),
    }).collect()
}

#[test]
fn replies_notifications_and_the_end_as_before() {
    let got = run_on(b"%begin 1 1 0\nthe attach\n%end 1 1 0\n%begin 2 2 1\na\nb\n%end 2 2 1\n%window-add @3\r\n%begin 3 3 1\n%error 3 3 1\n%exit\n%window-add @4\n");
    assert_eq!(got, ["r:a|b", "n:%window-add @3", "r:", "gone"]);
}

#[test]
fn output_is_scanned_and_never_forwarded_and_a_line_that_is_no_utf8_ends_nothing() {
    let got = run_on(b"%output %7 \\033]9;4;1;57\\007\n%output %7 \xff\xfe\\015\\012\n%output %7 plain\n%window-add @3\n");
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(got[0].starts_with("c:if -F -t '%7' ") && got[0].contains("@progress '1;57;"), "{got:?}");
    assert_eq!(got[1..], ["n:%window-add @3", "gone"]);
}

#[test]
fn a_reply_that_looks_like_output_stays_a_reply() {
    let got = run_on(b"%begin 2 2 1\n%output %7 \\033]9;4;1;57\\007\nsecond\n%end 2 2 1\n");
    assert_eq!(got, ["r:%output %7 \\033]9;4;1;57\\007|second", "gone"]);
}

#[test]
fn a_report_split_over_two_lines_and_two_panes_apart() {
    let got = run_on(b"%output %1 \\033]9;4;1;\n%output %2 \\033]9;4;1;9\\007\n%output %1 25\\007\n");
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(got[0].contains("-t '%2'") && got[0].contains("@progress '1;9;"), "{got:?}");
    assert!(got[1].contains("-t '%1'") && got[1].contains("@progress '1;25;"), "{got:?}");
}

#[test]
fn a_line_over_the_buffer_with_a_report_across_its_edge_is_read_whole() {
    let mut line = b"%output %4 ".to_vec();
    line.extend(std::iter::repeat_n(b'x', 65536 - line.len() - 4)); // the sequence starts four bytes before the 64 KiB the reader buffers
    line.extend_from_slice(b"\\033]9;4;1;33\\007");
    line.extend(std::iter::repeat_n(b'y', 6000));
    line.push(b'\n');
    let got = run_on(&line);
    assert!(got.len() == 2 && got[0].contains("-t '%4'") && got[0].contains("@progress '1;33;"), "{got:?}");
}

#[test]
fn output_inside_the_attach_block_is_no_output_and_a_reply_with_raw_bytes_is_one_reply() {
    let got = run_on(b"%begin 1 1 0\n%output %7 \\033]9;4;1;5\\007\n%end 1 1 0\n%begin 2 2 1\nfine \xff\xfe\n%end 2 2 1\n");
    assert_eq!(got, ["r:fine \u{fffd}\u{fffd}", "gone"]);
}

#[test]
fn the_guards_pause_and_continue_reach_no_sidebar_and_one_inside_a_reply_stays_in_it() {
    let got = run_on(b"%pause %7\n%window-add @3\n%continue %7\n%begin 2 2 1\n%pause %7\n%end 2 2 1\n");
    assert_eq!(got, ["n:%window-add @3", "r:%pause %7", "gone"]);
}

#[test]
fn a_chat_change_goes_to_the_hub_and_never_to_a_sidebar() {
    let sub = "%subscription-changed tabrail-chat $0 @3 1 - : @3|0|waiting||||p";
    let got = run_on(format!("%window-add @3\n{sub}\n%subscription-changed other $0 @3 1 - : x\n%output %7 plain\n{sub}\n").as_bytes());
    assert_eq!(got, ["n:%window-add @3".to_string(), format!("chat:{sub}"), "n:%subscription-changed other $0 @3 1 - : x".to_string(), format!("chat:{sub}"), "gone".to_string()]);
}
