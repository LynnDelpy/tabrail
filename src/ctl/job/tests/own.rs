//! ctl/job.rs: what a command is given (no stdin, no tty, a session of its own) and what a drop leaves it. Real `sh`.
use super::{alive, dir, finish, sh, wait_for};
use crate::ctl::job::{Job, Out};
use std::time::{Duration, Instant};

#[test]
fn a_command_has_no_stdin_no_terminal_and_a_session_of_its_own() {
    let ours = std::process::Command::new("ps").args(["-o", "sid=", "-p", &std::process::id().to_string()]).output().unwrap();
    let ours = String::from_utf8_lossy(&ours.stdout).trim().to_string();
    let script = "readlink /proc/$$/fd/0; ps -o sid=,tty= -p $$";
    let Out::Done(0, text) = finish(&sh(script, &[]), 5).0 else { panic!("it did not end well") };
    let (stdin, rest) = text.split_once('\n').unwrap();
    let words: Vec<&str> = rest.split_whitespace().collect();
    assert_eq!((stdin, words.len(), words[1]), ("/dev/null", 2, "?"), "stdin and terminal: {text:?}");
    assert_ne!(words[0], ours, "a session of its own, not the panel's");
}

#[test]
fn dropping_a_running_job_kills_nothing_and_never_closes_its_pipe_under_it() {
    let d = dir("drop");
    let (done, pid) = (d.join("done"), d.join("pid"));
    let script = format!("echo $$ > {}; echo first; sleep 1; echo second; sleep 1; echo ok > {}", pid.display(), done.display());
    drop(Job::start(&sh(&script, &[]), Duration::from_secs(30)).unwrap());
    assert_eq!(wait_for(&done), "ok", "it ran to its end: a write after the drop met an open pipe, not SIGPIPE");
    let (pid, until) = (wait_for(&pid), Instant::now() + Duration::from_secs(5));
    while alive(&pid) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!alive(&pid));
    let _ = std::fs::remove_dir_all(&d);
}
