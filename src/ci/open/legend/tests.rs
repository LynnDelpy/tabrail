//! ci/open/legend.rs: the legend by state, the log's view, no command, no URL, a run that is gone, the size where it gives way.
use super::{body, legend};
use crate::ci::open::{clean::strip, screen::screen, stage::Stage, Open};
use crate::ci::{parse::parse, runs::State};
use crate::draw::fg;

fn open(state: &str, url: &str, cmd: bool) -> Open {
    let run = parse(&format!("1\trepo-a\tmain\tbuild\t800\t{state}\t{url}\n")).remove(0);
    Open::new(run, cmd.then(|| vec!["ctl".to_string()]))
}

fn text(o: &Open, width: usize) -> String {
    strip(&legend(o, width).unwrap()).trim_end().to_string()
}

#[test]
fn a_run_that_runs_or_waits_names_its_stop_and_one_that_is_over_its_restart() {
    for state in ["running", "queued"] {
        assert_eq!(text(&open(state, "https://ci.example/1", true), 40), "  l log  c stop  ← back", "{state}");
    }
    for state in ["passed", "failed", "cancelled"] {
        assert_eq!(text(&open(state, "https://ci.example/1", true), 40), "  l log  r restart  ← back", "{state}");
    }
}

#[test]
fn the_log_view_offers_the_stages_and_the_rest_is_as_the_state_says() {
    let mut o = open("failed", "https://ci.example/1", true);
    o.log = true;
    assert_eq!(text(&o, 40), "  l stages  r restart  ← back");
}

#[test]
fn with_no_command_it_is_the_way_back_alone_and_with_no_url_the_log_and_no_stop_or_restart() {
    assert_eq!(text(&open("running", "https://ci.example/1", false), 40), "  ← back");
    assert_eq!(text(&open("passed", "", true), 40), "  l log  ← back", "plan() refuses a run with no URL");
    assert_eq!(text(&open("running", "ftp://ci.example/1", true), 40), "  l log  ← back");
}

#[test]
fn a_run_that_is_gone_keeps_the_keys_of_the_state_the_list_last_gave_as_plan_acts_on_it() {
    let mut o = open("running", "https://ci.example/1", true);
    o.gone = true;
    assert!(!o.live());
    assert_eq!(text(&o, 40), "  l log  c stop  ← back", "c still cancels it: target() takes the run as it was");
    o.run.state = State::Passed;
    assert_eq!(text(&o, 40), "  l log  r restart  ← back");
}

#[test]
fn the_row_is_dim_cut_to_the_width_and_none_where_there_is_no_column() {
    let o = open("running", "https://ci.example/1", true);
    assert!(legend(&o, 40).unwrap().starts_with(&fg("dim")));
    assert_eq!(text(&o, 12), "  l log  c s", "cut as every row is");
    assert!(legend(&o, 0).is_none());
}

#[test]
fn a_panel_of_four_rows_or_fewer_has_no_legend_and_five_rows_give_it_one_above_the_url_row() {
    assert_eq!([0, 1, 2, 3, 4, 5, 9].map(body), [(0, false), (0, false), (0, false), (1, false), (2, false), (2, true), (6, true)]);
    let o = open("running", "https://ci.example/1", true);
    let lines = |h| screen(&o, (50, h), 1000).iter().map(|l| strip(l).trim_end().to_string()).collect::<Vec<_>>();
    assert!(lines(4).iter().all(|l| !l.contains("← back")) && lines(4).len() == 4);
    let l = lines(5);
    assert_eq!((l.len(), l[3].as_str(), l[4].as_str()), (5, "  l log  c stop  ← back", "https://ci.example/1"));
}

#[test]
fn the_last_stage_can_be_scrolled_into_view_just_above_the_legend() {
    let mut o = open("running", "https://ci.example/1", true);
    o.stages = (0..6).map(|i| Stage { name: format!("s{i}"), state: State::Passed, secs: 1 }).collect();
    o.feeds[0].at = 1000;
    o.fit(body(7).0);
    assert_eq!(o.span(), (0, 3), "six stages, four rows in view: two to scroll");
    o.top = 99;
    o.fit(body(7).0);
    let l: Vec<String> = screen(&o, (50, 7), 1000).iter().map(|l| strip(l).trim_end().to_string()).collect();
    assert!(l[4].contains("s5") && l[5].contains("← back") && l[6] == "https://ci.example/1", "{l:?}");
}

#[test]
fn a_message_or_a_question_on_the_last_row_leaves_the_legend_above_it_and_a_narrow_panel_cuts_it_from_the_right() {
    let mut o = open("running", "https://ci.example/1", true);
    o.msg = Some("stop repo-a main? y/n".into());
    let l: Vec<String> = screen(&o, (50, 6), 1000).iter().map(|l| strip(l).trim_end().to_string()).collect();
    assert_eq!((l[4].as_str(), l[5].as_str()), ("  l log  c stop  ← back", "stop repo-a main? y/n"));
    o.msg = None;
    let narrow = strip(&screen(&o, (20, 6), 1000)[4]);
    assert_eq!((narrow.chars().count(), narrow.trim_end()), (19, "  l log  c stop  ←"), "the panel's width less the one column kept free, cut as every row is");
}

#[test]
fn the_panels_turn_fits_the_open_run_to_the_body_the_screen_draws() {
    let turn = include_str!("../../turn.rs");
    assert!(turn.contains("open.fit(open::body(size.1).0)"), "the scroll bounds and the drawn body must come from the same number (the last stage out of reach otherwise)");
}

