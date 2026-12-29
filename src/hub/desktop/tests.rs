use super::*;
use std::process::Command;

#[test]
fn the_limit_is_eight_seconds_and_a_test_can_shorten_it_to_one_up_to_eight() {
    assert_eq!(limit(None), Duration::from_secs(8));
    for (v, secs) in [("1", 1), ("5", 5), ("8", 8), ("0", 8), ("9", 8), ("-1", 8), ("x", 8), ("", 8)] {
        assert_eq!(limit(Some(v)), Duration::from_secs(secs), "{v:?}");
    }
}

#[test]
fn a_process_that_outlives_its_limit_is_killed_and_one_that_ends_is_left_alone() {
    let child = Command::new("sleep").arg("30").spawn().expect("sleep");
    let pid = child.id();
    let t = Instant::now();
    watch(child, Duration::from_millis(200));
    assert!(t.elapsed() < Duration::from_secs(3), "the watch ends at the limit: {:?}", t.elapsed());
    assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists(), "killed and reaped");
    let quick = Command::new("true").spawn().expect("true");
    let t = Instant::now();
    watch(quick, Duration::from_secs(5));
    assert!(t.elapsed() < Duration::from_secs(2), "a process that has ended ends the watch: {:?}", t.elapsed());
}

#[test]
fn a_machine_without_the_tool_starts_nothing() {
    assert!(start("tabrail-no-such-notify-send", "x").is_none());
    let mut there = start("true", "x").expect("a program that is there starts");
    let _ = there.wait();
}
