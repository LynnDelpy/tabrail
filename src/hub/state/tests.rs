use super::*;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::Duration;

/// A State whose "tmux" is a cat that ignores what it is sent.
fn state() -> State {
    let cat = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::null()).spawn().expect("cat");
    State::new(cat.stdin.expect("piped"))
}

/// A sidebar's two ends: the hub's, and the one a test reads what the sidebar would.
fn sidebar() -> (UnixStream, UnixStream) {
    let (hub, theirs) = UnixStream::pair().expect("pair");
    theirs.set_read_timeout(Some(Duration::from_millis(500))).expect("timeout");
    (hub, theirs)
}

fn got(end: &UnixStream, n: usize) -> Vec<String> {
    BufReader::new(end).lines().take(n).map_while(Result::ok).collect()
}

#[test]
fn replies_go_to_the_sidebar_that_asked_in_the_order_it_asked() {
    let (mut st, (a, a_end), (b, b_end)) = (state(), sidebar(), sidebar());
    let (ia, ib) = (st.join(a), st.join(b));
    st.command(ia, "display -p 1");
    st.command(ib, "display -p 2");
    st.command(ia, "display -p 3");
    st.reply(&["1".to_string()]);
    st.reply(&[]);
    st.reply(&["3".to_string(), "".to_string()]);
    assert_eq!(got(&a_end, 5), ["r 1", "e", "r 3", "r ", "e"]);
    assert_eq!(got(&b_end, 1), ["e"]);
}

#[test]
fn replies_of_the_hubs_own_command_whatever_their_number_are_dropped_up_to_its_marker_and_shift_nobody_else() {
    let (mut st, (a, a_end)) = (state(), sidebar());
    let ia = st.join(a);
    st.command(ia, "x");
    st.own("if -F 1 \"refresh-client -A '%3:on'\""); // an if whose condition holds: two replies, then the marker's
    st.command(ia, "y");
    st.reply(&["x".to_string()]);
    st.reply(&[]);
    st.reply(&[]);
    st.reply(&["tabrail-sync".to_string()]);
    st.reply(&["y".to_string()]);
    assert_eq!(got(&a_end, 4), ["r x", "e", "r y", "e"]);
}

#[test]
fn the_hubs_own_command_and_its_marker_are_written_together() {
    let mut cat = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("cat");
    let (stdin, stdout) = (cat.stdin.take().expect("piped"), cat.stdout.take().expect("piped"));
    State::new(stdin).own("set -pu -t '%3' @progress");
    let lines: Vec<String> = BufReader::new(stdout).lines().take(2).map_while(Result::ok).collect();
    assert_eq!(lines, ["set -pu -t '%3' @progress", "display-message -p tabrail-sync"]);
}

#[test]
fn the_reply_of_a_sidebar_that_left_is_dropped_and_shifts_nobody_else() {
    let (mut st, (a, _a_end), (b, b_end)) = (state(), sidebar(), sidebar());
    let (ia, ib) = (st.join(a), st.join(b));
    st.command(ia, "x");
    st.command(ib, "y");
    assert!(!st.leave(ia));
    st.reply(&["for a".to_string()]);
    st.reply(&["for b".to_string()]);
    assert_eq!(got(&b_end, 2), ["r for b", "e"]);
}

#[test]
fn a_hidden_sidebar_is_passed_only_what_it_follows() {
    let (mut st, (a, a_end), (b, b_end)) = (state(), sidebar(), sidebar());
    let (_ia, ib) = (st.join(a), st.join(b)); // joined shown
    st.view(ib).map(|v| (v.shown, v.window) = (false, "@4".into()));
    st.note("%window-renamed @9 x");
    st.note("%session-window-changed $1 @4");
    assert_eq!(got(&a_end, 2), ["n %window-renamed @9 x", "n %session-window-changed $1 @4"]);
    assert_eq!(got(&b_end, 1), ["n %session-window-changed $1 @4"]);
}

#[test]
fn a_sidebar_that_cannot_be_written_to_is_dropped() {
    let (mut st, (a, a_end), (b, b_end)) = (state(), sidebar(), sidebar());
    let (_ia, ib) = (st.join(a), st.join(b));
    drop(a_end);
    st.note("%window-add @1");
    assert_eq!(got(&b_end, 1), ["n %window-add @1"]);
    assert!(st.leave(ib), "the one that could not be written to is gone already");
}

#[test]
fn when_tmux_is_gone_every_sidebar_is_told() {
    let (mut st, (a, a_end), (b, b_end)) = (state(), sidebar(), sidebar());
    st.join(a);
    st.join(b);
    st.gone();
    assert_eq!((got(&a_end, 1), got(&b_end, 1)), (vec!["x".to_string()], vec!["x".to_string()]));
}
