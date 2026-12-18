//! ctl/note.rs: the words for a command's end.
use super::{of, Out};

fn say(out: Out) -> Option<String> {
    of("tun-a", out)
}

#[test]
fn a_success_says_its_last_line_and_a_failure_its_code_and_that_line() {
    assert_eq!(say(Out::Done(0, "starting\ntun-a up\n\n".into())).as_deref(), Some("tun-a up"));
    assert_eq!(say(Out::Done(0, String::new())).as_deref(), Some("tun-a: done"));
    assert_eq!(say(Out::Done(3, "needs a password\n".into())).as_deref(), Some("tun-a: failed (code 3): needs a password"));
    assert_eq!(say(Out::Done(3, "  \n".into())).as_deref(), Some("tun-a: failed (code 3)"));
}

#[test]
fn timeouts_floods_and_the_waiting_one() {
    assert_eq!(say(Out::Timeout).as_deref(), Some("tun-a: timed out"));
    assert_eq!(say(Out::Flood).as_deref(), Some("tun-a: failed (too much output)"));
    assert_eq!(say(Out::Waiting), None);
}

#[test]
fn a_program_that_could_not_run_names_no_program_and_a_control_character_is_no_text() {
    assert_eq!(say(Out::Done(127, "timeout: failed to run command '/x/y': No such file\n".into())).as_deref(), Some("tun-a: failed (code 127): the command could not run"));
    assert_eq!(say(Out::Done(0, "ok \x1b[31mred\x07\n".into())).as_deref(), Some("ok [31mred"));
}
