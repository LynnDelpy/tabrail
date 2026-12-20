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
