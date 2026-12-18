//! ci/open/stage.rs: what `CMD detail URL` prints.
use super::parse;
use crate::ci::runs::State;

#[test]
fn a_line_is_name_state_and_seconds() {
    let s = parse("build\tpassed\t30\ntest\trunning\t12\nship\tqueued\t0\nlint\tfailed\t7\nold\tcancelled\t1\n").unwrap();
    assert_eq!(s.len(), 5);
    assert_eq!((s[0].name.as_str(), s[0].state, s[0].secs), ("build", State::Passed, 30));
    assert!(s[1].state == State::Running && s[2].state == State::Queued && s[3].state == State::Failed && s[4].state == State::Cancelled);
}

#[test]
fn a_line_that_is_no_stage_is_skipped_and_text_with_none_is_no_answer() {
    let s = parse("build\tpassed\t30\nnot a stage\nx\tweird\t3\ny\tpassed\tlots\n").unwrap();
    assert_eq!(s.len(), 1);
    assert!(parse("<html>503</html>\nservice unavailable\n").is_none(), "an error page is no stages");
    assert!(parse("").unwrap().is_empty() && parse("\n \n").unwrap().is_empty(), "nothing printed is no stages");
}

#[test]
fn a_name_has_no_escape_sequence_and_a_run_has_a_most() {
    assert_eq!(parse("\x1b[31mbuild\x1b[0m\tpassed\t1\n").unwrap()[0].name, "build");
    let many: String = (0..800).map(|i| format!("s{i}\tpassed\t1\n")).collect();
    assert_eq!(parse(&many).unwrap().len(), 500);
}
