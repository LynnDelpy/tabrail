//! args.rs: which mode an argument list asks for, what the flags answer, and the rival sidebar in a window.
use super::{answer, classify, rival, say, Mode};
use std::io::{self, Write};

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_argument_is_the_sidebar_and_each_mode_is_its_own() {
    assert_eq!(classify(&args(&["tabrail"])), Mode::Sidebar);
    for (flag, mode) in [("--agents", Mode::Agents), ("--ci", Mode::Ci), ("--conn", Mode::Conn), ("--git", Mode::Git), ("--backup", Mode::Backup), ("--settings", Mode::Settings), ("--keys", Mode::Keys), ("--corner", Mode::Corner), ("--theme", Mode::Theme)] {
        assert_eq!(classify(&args(&["tabrail", flag])), mode, "{flag}");
    }
    assert_eq!(classify(&args(&["tabrail", "--hub", "$0", "/run/x.sock"])), Mode::Hub);
}

#[test]
fn a_mode_with_an_extra_argument_is_unchanged_but_the_hub_takes_exactly_its_two() {
    assert_eq!(classify(&args(&["tabrail", "--agents", "x", "y"])), Mode::Agents);
    for (flag, mode) in [("--ci", Mode::Ci), ("--conn", Mode::Conn), ("--git", Mode::Git), ("--backup", Mode::Backup), ("--settings", Mode::Settings), ("--keys", Mode::Keys), ("--corner", Mode::Corner), ("--theme", Mode::Theme)] {
        assert_eq!(classify(&args(&["tabrail", flag, "x"])), mode, "{flag}");
    }
    assert_eq!((classify(&args(&["tabrail", "--version", "x"])), classify(&args(&["tabrail", "--help", "x"]))), (Mode::Version, Mode::Help));
    assert_eq!(classify(&args(&["tabrail", "--hub"])), Mode::Unknown);
    assert_eq!(classify(&args(&["tabrail", "--hub", "$0"])), Mode::Unknown);
    assert_eq!(classify(&args(&["tabrail", "--hub", "$0", "/s", "extra"])), Mode::Unknown);
}

#[test]
fn the_two_flags_are_known_and_anything_else_is_not() {
    assert_eq!(classify(&args(&["tabrail", "--version"])), Mode::Version);
    assert_eq!(classify(&args(&["tabrail", "--help"])), Mode::Help);
    for bad in ["--verison", "-V", "-h", "version", "", "--", "--Agents", "/tmp/file"] {
        assert_eq!(classify(&args(&["tabrail", bad])), Mode::Unknown, "{bad:?}");
    }
}

#[test]
fn the_flags_answer_with_0_0_and_2_and_a_mode_that_runs_answers_nothing() {
    assert_eq!((answer(&Mode::Version), answer(&Mode::Help), answer(&Mode::Unknown)), (Some(0), Some(0), Some(2)));
    for mode in [Mode::Sidebar, Mode::Hub, Mode::Agents, Mode::Ci, Mode::Conn, Mode::Git, Mode::Settings, Mode::Keys, Mode::Corner, Mode::Theme] {
        assert_eq!(answer(&mode), None, "{mode:?}");
    }
}

#[test]
fn another_pane_marked_as_a_sidebar_is_a_rival_and_the_own_pane_is_not() {
    assert_eq!(rival("$0 1234 @1 ", "%5"), None, "no pane of the window is a sidebar");
    assert_eq!(rival("$0 1234 @1 %5 ", "%5"), None, "the sidebar's own pane, restarted in place");
    assert_eq!(rival("$0 1234 @1 %2 ", "%5"), Some("%2"));
    assert_eq!(rival("$0 1234 @1 %5 %2 ", "%5"), Some("%2"), "its own and another");
    assert_eq!(rival("$0 1234 @1 %2 %7 ", "%5"), Some("%2"));
    assert_eq!(rival("", "%5"), None, "tmux gave no answer: nothing to refuse by");
    assert_eq!(rival("$0 1234", "%5"), None);
    assert_eq!(rival("$0 1234 @1 %12 ", "%1"), Some("%12"), "an id that starts like the own one is another pane");
}

struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_message_is_one_write_and_a_closed_pipe_is_no_panic() {
    let mut out = Vec::new();
    say(&mut out, "one\ntwo");
    assert_eq!(out, b"one\ntwo\n");
    say(Closed, "nobody reads this"); // a `| head -1` that left: no panic, no other exit status
}
