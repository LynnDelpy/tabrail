//! git/source.rs: what a command's end leaves in the table and the mark. Now is passed in, never read.
use super::Source;
use crate::ci::{job::Out, screen::Note};

const ROWS: &str = "pr\tp1\trepo-a\t#1\topen\t900\turl\nrepo\tr1\tdocs\tmain\tdirty\t800\t/p\nstat\t1\tPRs\t1\t\t0\n";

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

fn started() -> Source {   // a command named, 120 s interval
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
    assert_eq!((note(&s, 1050), s.table.view().len(), s.table.title()), ("fresh".to_string(), 2, "1 PRs".to_string()));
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
    assert_eq!(note(&s, 1240), "fresh");
    assert_eq!(note(&s, 1241), "stale 241");
    s.settle(done(true, "<html>oops</html>\n"), 1250);
    assert_eq!((note(&s, 1250), s.table.view().len()), ("stale 250".to_string(), 2));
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
fn the_interval_is_the_option_from_1_to_86400_seconds_else_120() {
    for (text, want) in [("", 120), ("0", 120), ("-5", 120), ("abc", 120), ("86401", 120), ("1", 1), ("30", 30), (" 90 ", 90), ("86400", 86400)] {
        assert_eq!(super::every_of(text), want, "{text:?}");
    }
}
