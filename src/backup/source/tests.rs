//! backup/source.rs: what a command's end leaves in the table and the mark. Now is passed in, never read.
use super::Source;
use crate::ci::{job::Out, screen::Note};

const ROWS: &str = "backup\ta1\tbackup-a\tdaily\tfailed\t900\turl\nbackup\tb1\tbackup-b\tweekly\tok\t800\nstat\tfailed\tfailed\t1\t\t\n";

fn done(ok: bool, text: &str) -> Out {
    Out::Done(ok, text.into())
}

fn note(s: &Source, now: i64) -> String {
    match s.note(now) {
        Note::Unset => "unset".into(),
        Note::First => "first".into(),
        Note::Fresh => "fresh".into(),
        Note::Stale(age) => format!("stale {age}"),
        Note::Down(why) => format!("down: {why}"),
        Note::Say(text) => text,
    }
}

fn started() -> Source {   // a command named, 300 s interval
    let mut s = Source::new();
    s.cmd = "fake".into();
    s
}

#[test]
fn no_command_is_unset_and_a_first_answer_is_fresh() {
    assert_eq!(note(&Source::new(), 1000), "unset");
    let mut s = started();
    assert_eq!(note(&s, 1000), "first");
    s.settle(done(true, ROWS), 1000);
    assert_eq!((note(&s, 1050), s.table.view().len(), s.table.title()), ("fresh".to_string(), 2, "1 failed".to_string()));
}

#[test]
fn a_failing_command_keeps_its_rows_and_marks_them_stale_with_their_age() {
    let mut s = started();
    s.settle(done(true, ROWS), 1000);
    s.settle(done(false, ""), 1060);
    assert_eq!((note(&s, 1060), s.table.view().len()), ("stale 60".to_string(), 2));
    s.settle(Out::Timeout, 1180);
    assert_eq!(note(&s, 1180), "stale 180");
    s.settle(done(true, ROWS), 1200);
    assert_eq!(note(&s, 1200), "fresh");
}

#[test]
fn no_good_answer_for_twice_the_interval_is_stale_too_and_an_error_page_is_no_answer() {
    let mut s = started();
    s.settle(done(true, ROWS), 1000);
    assert_eq!(note(&s, 1600), "fresh");
    assert_eq!(note(&s, 1601), "stale 601");
    s.settle(done(true, "<html>oops</html>\n"), 1650);
    assert_eq!((note(&s, 1650), s.table.view().len()), ("stale 650".to_string(), 2));
    let mut never = started();
    never.settle(Out::Timeout, 1000);
    assert_eq!(note(&never, 1000), "down: the command timed out");
}

#[test]
fn hidden_asks_for_a_refresh_at_once_and_an_empty_answer_is_an_answer() {
    let mut s = started();
    s.next = 5000;
    s.hide();
    assert_eq!(s.next, 0);
    s.settle(done(true, ROWS), 1000);
    s.settle(done(true, ""), 1100);
    assert_eq!((s.table.view().len(), note(&s, 1100)), (0, "fresh".to_string()));
}

#[test]
fn the_interval_is_the_option_from_1_to_86400_seconds_else_300() {
    for (text, want) in [("", 300), ("0", 300), ("-5", 300), ("abc", 300), ("86401", 300), ("1", 1), ("30", 30), (" 90 ", 90), ("86400", 86400)] {
        assert_eq!(super::every_of(text), want, "{text:?}");
    }
    assert_eq!(Source::new().every, 300);
}

#[test]
fn a_failing_command_that_printed_rows_updates_and_adds_them_and_keeps_the_others() {
    let mut s = started();
    s.settle(done(true, ROWS), 1000);
    s.settle(done(false, "backup\ta1\tbackup-a\tdaily\tok\t950\nbackup\tc1\tbackup-c\tdaily\trunning\t940\n"), 1060);
    let words: Vec<String> = s.table.view().iter().map(|r| format!("{} {}", r.id, r.state.word())).collect();
    assert_eq!(words, ["c1 running", "b1 ok", "a1 ok"], "c1 is new, a1 updated (its newer run), b1 kept");
    assert_eq!(note(&s, 1060), "stale 60");
}

#[test]
fn the_options_are_read_again_in_5_seconds_while_no_command_is_named_else_after_the_interval() {
    assert_eq!((super::wait("", 300), super::wait("", 3), super::wait("fake", 300)), (5, 3, 300));
}
