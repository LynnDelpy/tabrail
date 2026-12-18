//! ci/open/screen.rs: the clock of a run that is gone or over, and a pane too small to hold anything.
use super::{lines, open, stages};
use crate::ci::open::screen::screen;

#[test]
fn a_run_that_is_gone_stands_still_and_a_stage_stops_counting_once_the_run_is_over() {
    let mut o = open("running", true);
    o.gone = true;
    o.gone_at = 1000;
    assert_eq!(lines(&o, (50, 4), 1000)[0], lines(&o, (50, 4), 9000)[0], "its time stops where it went");
    let mut over = open("passed", true);
    stages(&mut over);
    assert_eq!(lines(&over, (50, 8), 1005)[2], lines(&over, (50, 8), 1100)[2], "its last stage still says running, the clock is not running");
    assert_ne!(lines(&open("running", true), (50, 9), 1000)[4], lines(&open("running", true), (50, 9), 1010)[4], "what the list gave counts on");
}

#[test]
fn a_sliver_of_a_pane_draws_without_panicking_and_keeps_its_height() {
    let mut o = open("running", true);
    stages(&mut o);
    for (w, h) in [(0, 0), (1, 0), (0, 1), (1, 1), (1, 2), (2, 33), (3, 1), (9, 2), (9, 5)] {
        for log in [false, true] {
            o.log = log;
            assert_eq!(screen(&o, (w, h), 1005).len(), h, "{w}x{h} log {log}");
        }
    }
}
