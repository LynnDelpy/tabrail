//! ci/open/screen.rs: the run's line, its stages, the log, what the list gave, the last row.
use super::screen;

mod clock;
use crate::ci::open::{clean::strip, stage::Stage, Open};
use crate::ci::{parse::parse, runs::State};

pub(super) fn open(state: &str, cmd: bool) -> Open {
    let run = parse(&format!("1\trepo-a\tmain\tbuild\t800\t{state}\thttps://ci.example/1\n")).remove(0);
    Open::new(run, cmd.then(|| vec!["ctl".to_string()]))
}

pub(super) fn lines(o: &Open, size: (usize, usize), now: i64) -> Vec<String> {
    screen(o, size, now).iter().map(|l| strip(l)).collect()
}

pub(super) fn stages(o: &mut Open) {
    let s = |name: &str, state, secs| Stage { name: name.into(), state, secs };
    o.stages = vec![s("build", State::Passed, 65), s("test", State::Running, 12), s("ship", State::Queued, 0)];
    o.feeds[0].at = 1000;
}

#[test]
fn the_runs_line_on_top_its_stages_marked_the_running_one_counting_and_the_url_last() {
    let mut o = open("running", true);
    stages(&mut o);
    let l = lines(&o, (50, 8), 1005);
    assert_eq!(l.len(), 8);
    assert!(l[0].starts_with("  ⟳  repo-a  main") && l[0].trim_end().ends_with("3m25s"), "{:?}", l[0]);
    assert!(l[1].starts_with("  ✓  build") && l[1].trim_end().ends_with("1m05s"), "{:?}", l[1]);
    assert!(l[2].starts_with("  ⟳  test") && l[2].trim_end().ends_with("17s"), "12 s when read, 5 s since: {:?}", l[2]);
    assert!(l[3].starts_with("  ◌  ship"), "{:?}", l[3]);
    assert_eq!(l[7].trim_end(), "https://ci.example/1");
    assert!(lines(&o, (50, 8), 1010)[2].trim_end().ends_with("22s"), "it counts on");
}

#[test]
fn the_stages_scroll_and_the_screen_never_outgrows_its_size() {
    let mut o = open("running", true);
    stages(&mut o);
    o.top = 2;
    let l = lines(&o, (50, 4), 1005);
    assert!(l[1].starts_with("  ◌  ship") && l.len() == 4, "{l:?}");
    assert!(lines(&o, (30, 5), 1005).iter().all(|l| l.chars().count() <= 29), "one column kept free, as the list does");
    assert_eq!(screen(&o, (50, 0), 1005).len(), 0);
}

#[test]
fn without_stages_the_view_shows_what_the_list_gave_with_the_time_counting() {
    let o = open("running", true);
    let l = lines(&o, (50, 9), 1000).join("\n");
    for want in ["name     repo-a", "ref      main", "stage    build", "state    running  3m20s", "started  3m ago"] {
        assert!(l.contains(want), "{want}: {l}");
    }
    assert!(lines(&open("failed", false), (50, 9), 1000).iter().any(|l| l.trim_end() == "  state    failed"));
}

#[test]
fn the_log_view_shows_the_end_the_log_tag_and_says_how_to_set_the_command_when_there_is_none() {
    let mut o = open("running", true);
    o.log = true;
    o.text = (0..20).map(|i| format!("line {i}")).collect();
    let l = lines(&o, (50, 7), 1000);
    assert_eq!(l[1..5], ["line 16", "line 17", "line 18", "line 19"].map(|s| format!("{s:<49}")));
    assert_eq!(l[5].trim_end(), "  l stages  c stop  ← back", "the legend, above the URL row");
    assert!(l[6].contains("https://ci.example/1") && l[6].trim_end().ends_with("log"), "{:?}", l[6]);
    o.back = 3;
    assert!(lines(&o, (50, 7), 1000)[4].starts_with("line 16"));
    let mut none = open("running", false);
    none.log = true;
    assert!(lines(&none, (60, 6), 1000)[1].contains("no @tabrail_ci_ctl (README)"));
    o.text.clear();
    assert!(lines(&o, (50, 6), 1000)[1].contains("waiting for the log"));
}

#[test]
fn gone_and_stale_are_on_the_last_row_stale_with_its_age_and_why_when_nothing_was_ever_read() {
    let mut o = open("passed", true);
    stages(&mut o);
    o.gone = true;
    o.feeds[0].failed = Some("the command timed out");
    let last = lines(&o, (60, 6), 1125)[5].clone();
    assert!(last.starts_with("https://ci.example/1") && last.trim_end().ends_with("gone  stale 2m"), "{last:?}");
    let mut never = open("running", true);
    never.feeds[0].failed = Some("the command failed");
    assert!(lines(&never, (60, 6), 1000)[5].trim_end().ends_with("the command failed"));
}
