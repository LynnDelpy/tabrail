//! ci/open.rs and open/read.rs: a read for the view shown, when the next is due, a failure, the page hidden, a run that is gone.
//! Real `sh` for the command: its words are `sh -c SCRIPT sh`, so `$1` is the verb and `$2` the URL.
use super::Open;
use crate::ci::{parse::parse, runs::Run};
use std::time::{Duration, Instant};

mod edge;
mod more;

pub(super) fn run(state: &str, url: &str) -> Run {
    parse(&format!("1\trepo-a\tmain\tbuild\t100\t{state}\t{url}\n")).remove(0)
}

pub(super) fn open(state: &str, script: &str) -> Open {
    Open::new(run(state, "https://ci.example/1"), Some(["sh", "-c", script, "sh"].map(String::from).to_vec()))
}

/// Ticks at `now` until the read that runs has ended (it is the clock of the machine, not `now`, that the job runs by).
pub(super) fn settle(o: &mut Open, rows: &[&Run], now: i64) {
    let until = Instant::now() + Duration::from_secs(10);
    o.tick(rows, now);
    while o.fetch.is_some() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
        o.tick(rows, now);
    }
}

const SCRIPT: &str = r#"echo "$1 $2" >> "$LOG"; case $1 in detail) printf 'build\tpassed\t30\ntest\trunning\t12\n';; log) printf 'a\n\033[31mb\033[0m\n';; esac"#;

fn script(log: &std::path::Path) -> String {
    SCRIPT.replace("$LOG", &log.display().to_string())
}

fn calls(log: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(log).unwrap_or_default().lines().map(String::from).collect()
}

#[test]
fn a_read_gives_the_stages_every_5_s_while_the_run_runs_and_nothing_between() {
    let log = std::env::temp_dir().join(format!("tabrail-open-every-{}", std::process::id()));
    let (mut o, r) = (open("running", &script(&log)), run("running", "https://ci.example/1"));
    let rows = [&r];
    settle(&mut o, &rows, 1000);
    assert_eq!(o.stages.len(), 2);
    assert_eq!((o.feeds[0].at, o.feeds[0].failed), (1000, None));
    settle(&mut o, &rows, 1004);
    assert_eq!(calls(&log).len(), 1, "not yet due");
    settle(&mut o, &rows, 1005);
    assert_eq!(calls(&log), ["detail https://ci.example/1", "detail https://ci.example/1"]);
    let _ = std::fs::remove_file(&log);
}

#[test]
fn a_run_that_ends_is_read_once_more_at_once_and_then_no_more() {
    let log = std::env::temp_dir().join(format!("tabrail-open-end-{}", std::process::id()));
    let mut o = open("running", &script(&log));
    let (live, over) = (run("running", "https://ci.example/1"), run("passed", "https://ci.example/1"));
    settle(&mut o, &[&live], 1000);
    settle(&mut o, &[&over], 1001);
    assert_eq!(calls(&log).len(), 2, "it ended: read again at once, though 5 s were not up");
    settle(&mut o, &[&over], 1100);
    settle(&mut o, &[&over], 1200);
    assert_eq!(calls(&log).len(), 2, "and no more");
    assert!(!o.live());
    let _ = std::fs::remove_file(&log);
}

#[test]
fn the_log_view_reads_the_log_only_with_every_escape_gone() {
    let log = std::env::temp_dir().join(format!("tabrail-open-log-{}", std::process::id()));
    let (mut o, r) = (open("passed", &script(&log)), run("passed", "https://ci.example/1"));
    o.key(crate::input::keys::Key::Char('l'));
    settle(&mut o, &[&r], 1000);
    assert_eq!(o.text, ["a", "b"]);
    assert_eq!(calls(&log), ["log https://ci.example/1"]);
    let _ = std::fs::remove_file(&log);
}
