//! ctl/job.rs: what a command's end, its failure, its hang, its detached children and its drop leave. Real `sh`, no tmux.
use super::{Job, Out};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

mod own;

fn sh(script: &str, args: &[&str]) -> Vec<String> {
    ["sh", "-c", script, "sh"].iter().chain(args).map(|s| s.to_string()).collect()
}

fn finish(argv: &[String], limit: u64) -> (Out, Duration) {
    let (mut job, at) = (Job::start(argv, Duration::from_secs(limit)).unwrap(), Instant::now());
    loop {
        match job.poll() {
            Out::Waiting if at.elapsed() < Duration::from_secs(20) => std::thread::sleep(Duration::from_millis(10)),
            out => return (out, at.elapsed()),
        }
    }
}

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tabrail-ctl-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map(|_| dir).unwrap()
}

fn wait_for(path: &Path) -> String { // what a command wrote there, once it is all there
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        if text.ends_with('\n') || Instant::now() > until {
            return text.trim().to_string();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn alive(pid: &str) -> bool { // there, and no zombie
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| !s.contains(") Z"))
}

fn stop(pid: &str) { let _ = std::process::Command::new("kill").arg(pid).status(); }

#[test]
fn output_and_exit_status_and_stderr_one_stream_and_a_program_that_is_not_there() {
    assert!(matches!(finish(&["/nonexistent/tabrail-ctl".into()], 5).0, Out::Done(127, _)), "a failure, not a hang");
    assert!(matches!(finish(&sh("printf 'a\\nb\\n'; exit 3", &[]), 5).0, Out::Done(3, t) if t == "a\nb\n"));
    assert!(matches!(finish(&sh("echo out; echo err >&2", &[]), 5).0, Out::Done(0, t) if t == "out\nerr\n"));
}

#[test]
fn arguments_reach_the_program_one_by_one_never_as_a_shell_string() {
    let out = finish(&sh("printf '%s|' \"$@\"", &["a b", "$(echo x)", ";echo hi", "-n", "'q'"]), 5).0;
    assert!(matches!(out, Out::Done(0, t) if t == "a b|$(echo x)|;echo hi|-n|'q'|"));
}

#[test]
fn a_hang_ends_at_its_limit_and_what_it_detached_in_a_session_of_its_own_lives() {
    let d = dir("hang");
    let (own, held) = (d.join("own"), d.join("held"));
    let script = format!("setsid sleep 60 >/dev/null 2>&1 </dev/null & echo $! > {}; sleep 60 & echo $! > {}; wait", own.display(), held.display());
    let (out, took) = finish(&sh(&script, &[]), 1);
    assert!(matches!(out, Out::Timeout), "the limit ended it");
    assert!(took < Duration::from_secs(4), "within a second or two of the limit, not at the sleeps' end: {took:?}");
    let (own, held) = (wait_for(&own), wait_for(&held));
    std::thread::sleep(Duration::from_millis(300));
    assert!(alive(&own), "the process of a session of its own outlived it");
    assert!(!alive(&held), "the one in its group did not");
    stop(&own);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_process_that_holds_the_output_does_not_stall_the_panel() {
    let d = dir("hold");
    let pid = d.join("pid");
    let script = format!("sleep 60 & echo $! > {}; echo done", pid.display());
    let (out, took) = finish(&sh(&script, &[]), 30);
    assert!(matches!(out, Out::Done(0, t) if t == "done\n"), "its exit and what it printed, though the stream is held");
    assert!(took < Duration::from_secs(3), "not the limit and not the sleep: {took:?}");
    stop(&wait_for(&pid));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn more_output_than_the_cap_is_no_answer() {
    assert!(matches!(finish(&sh("yes | head -c 5000000", &[]), 20).0, Out::Flood));
    assert!(matches!(finish(&sh("yes | head -c 4194304", &[]), 20).0, Out::Done(0, t) if t.len() == 4 << 20));
}
