//! ci/source.rs: what a command's end does to the rows and to the mark, without tmux. Now is 1000 or later throughout.
use super::{Out, Source};
use crate::ci::screen::Note;

const RUN: &str = "1\tn\tb\ts\t900\trunning\tu\n";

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
        Note::Say(text) => format!("say: {text}"),
    }
}

fn started() -> Source {   // a command named, 30 s interval
    let mut s = Source::new();
    s.cmd = "fake".into();
    s
}

#[test]
fn a_good_answer_is_fresh_and_turns_stale_after_twice_the_interval_without_another() {
    let mut s = started();
    assert_eq!(note(&s, 1000), "first");
    s.settle(done(true, RUN), 1000);
    assert_eq!((note(&s, 1030).as_str(), note(&s, 1060).as_str(), note(&s, 1061).as_str()), ("fresh", "fresh", "stale 61"));
}

#[test]
fn a_timeout_marks_stale_at_once_not_when_the_age_rule_would() {
    let mut s = started();
    s.settle(done(true, RUN), 1000);
    s.settle(Out::Timeout, 1005);
    assert_eq!(note(&s, 1006), "stale 6");
    assert_eq!(s.table.view(1006).len(), 1, "its rows stay");
}

#[test]
fn a_failing_command_marks_stale_at_once_and_updates_what_it_printed() {
    let mut s = started();
    s.settle(done(true, RUN), 1000);
    s.settle(done(false, "2\tn\tb\ts\t990\trunning\tu\n"), 1005);
    assert_eq!((note(&s, 1006).as_str(), s.table.view(1006).len()), ("stale 6", 2));
}

#[test]
fn output_that_is_no_run_is_a_failure_not_an_empty_page() {
    let mut s = started();
    s.settle(done(true, RUN), 1000);
    s.settle(done(true, "<html>502</html>\n"), 1005);
    assert_eq!((note(&s, 1006).as_str(), s.table.view(1006).len()), ("stale 6", 1));
    s.settle(done(true, ""), 1010);   // nothing printed is an answer: no runs
    assert_eq!((note(&s, 1011).as_str(), s.table.view(1011).len()), ("fresh", 0));
}

#[test]
fn a_good_answer_clears_the_mark() {
    let mut s = started();
    s.settle(Out::Timeout, 1000);
    s.settle(done(true, RUN), 1010);
    assert_eq!(note(&s, 1011), "fresh");
}

#[test]
fn no_answer_ever_says_why() {
    let mut s = started();
    s.settle(Out::Timeout, 1000);
    assert_eq!(note(&s, 1001), "down: the command timed out");
    s.settle(done(false, ""), 1010);
    assert_eq!(note(&s, 1011), "down: the command failed");
}

#[test]
fn no_command_is_unset() {
    assert_eq!(note(&Source::new(), 1000), "unset");
}

#[test]
fn a_command_of_ours_ending_brings_a_refresh_to_now_and_one_more_in_5_s_two_in_an_interval_at_most() {
    let mut s = started();
    (s.every, s.next) = (30, 1030);
    s.soon(1005);
    assert_eq!((s.next, s.again), (1005, 1010), "now, and again in 5 s");
    assert!(s.early(1010), "the second of the two");
    (s.next, s.again) = (1100, 0);
    s.soon(1020);
    assert_eq!((s.next, s.again), (1100, 0), "a third inside the interval: no");
    s.soon(1040);
    assert_eq!(s.next, 1040, "a new interval: now");
}
