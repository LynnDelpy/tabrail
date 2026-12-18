//! ci/open/keys.rs: scrolling, the two views and the way back.
use super::{Open, ESC};
use crate::ci::{open::stage::Stage, parse::parse, runs::State};
use crate::input::keys::Key;

fn open() -> Open {
    let run = parse("1\trepo-a\tmain\tbuild\t100\trunning\thttps://ci.example/1\n").remove(0);
    let mut o = Open::new(run, None);
    o.stages = (0..10).map(|i| Stage { name: format!("s{i}"), state: State::Passed, secs: 1 }).collect();
    o.text = (0..30).map(|i| format!("line {i}")).collect();
    o.fit(4);
    o
}

#[test]
fn j_and_k_scroll_the_stages_and_stop_at_both_ends() {
    let mut o = open();
    for _ in 0..20 {
        assert!(o.key(Key::Down));
        o.fit(4);
    }
    assert_eq!((o.top, o.span()), (6, (6, 7)), "ten stages, four in view: the last top is the sixth");
    for _ in 0..20 {
        o.key(Key::Up);
        o.fit(4);
    }
    assert_eq!((o.top, o.span()), (0, (0, 7)));
}

#[test]
fn l_shows_the_log_at_its_end_and_k_scrolls_back_through_it() {
    let mut o = open();
    o.key(Key::Char('l'));
    assert!(o.log && o.back == 0 && o.feeds[1].next == 0);
    o.key(Key::Up);
    o.key(Key::Up);
    o.fit(4);
    assert_eq!((o.back, o.span()), (2, (24, 27)), "two lines back from the end of thirty, four in view");
    for _ in 0..99 {
        o.key(Key::Up);
    }
    o.fit(4);
    assert_eq!(o.back, 26, "no further than the first line");
    o.key(Key::Char('l'));
    assert!(!o.log && o.back == 0, "l again: the stages");
}

#[test]
fn esc_goes_from_the_log_to_the_stages_and_from_the_stages_to_the_list() {
    let mut o = open();
    o.key(Key::Char('l'));
    assert!(o.key(ESC) && !o.log, "the log: back to the stages, still open");
    assert!(!o.key(ESC), "the stages: the run is closed");
}

#[test]
fn a_view_change_kills_what_runs_for_the_other() {
    let mut o = Open::new(parse("1\ta\tb\ts\t1\trunning\thttps://ci.example/1\n").remove(0), Some(["sh", "-c", "sleep 30", "sh"].map(String::from).to_vec()));
    o.tick(&[], 1000);
    assert!(o.fetch.is_some());
    o.key(Key::Char('l'));
    assert!(o.fetch.is_none());
}
