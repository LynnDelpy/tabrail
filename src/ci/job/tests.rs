//! ci/job.rs: what a command's end, its failure, its hang and its drop leave. Real `sh`, no tmux.
use super::{Job, Out};
use std::time::{Duration, Instant};

mod holder;

fn finish(command: &str, limit: u64) -> Out {
    let mut job = Job::start(command, Duration::from_millis(limit)).unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        match job.poll() {
            Out::Waiting if Instant::now() < until => std::thread::sleep(Duration::from_millis(10)),
            out => return out,
        }
    }
}

fn wait_for(path: &std::path::Path) -> String {   // the pid a command wrote there, once it is all there
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        if text.ends_with('\n') || Instant::now() > until {
            return text.trim().to_string();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn alive(pid: &str) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
        && !std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default().contains(") Z")
}

#[test]
fn output_and_exit_status() {
    assert!(matches!(finish("printf 'a\\tb\\n'", 5000), Out::Done(true, t) if t == "a\tb\n"));
    assert!(matches!(finish("printf x; exit 3", 5000), Out::Done(false, t) if t == "x"));
}

#[test]
fn a_hang_is_killed_with_its_children() {
    let dir = std::env::temp_dir().join(format!("tabrail-ci-job-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pid = dir.join("pid");
    let command = format!("sleep 30 & echo $! > {}; wait", pid.display());
    assert!(matches!(finish(&command, 500), Out::Timeout));
    let child = wait_for(&pid);
    let until = Instant::now() + Duration::from_secs(5);
    while alive(&child) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!alive(&child), "the sleep the command started outlived it");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dropping_a_running_job_kills_it() {
    let dir = std::env::temp_dir().join(format!("tabrail-ci-drop-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pid = dir.join("pid");
    let job = Job::start(&format!("echo $$ > {}; exec sleep 30", pid.display()), Duration::from_secs(30)).unwrap();
    let child = wait_for(&pid);
    drop(job);
    let until = Instant::now() + Duration::from_secs(5);
    while alive(&child) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!alive(&child));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_command_that_cleans_up_after_term_gets_to() {
    let dir = std::env::temp_dir().join(format!("tabrail-ci-term-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (ready, done) = (dir.join("ready"), dir.join("done"));
    let command = format!("trap 'touch {}; exit 1' TERM; touch {}; sleep 30 & wait", done.display(), ready.display());
    let job = Job::start(&command, Duration::from_secs(30)).unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    while !ready.exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(job);
    let until = Instant::now() + Duration::from_secs(5);
    while !done.exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(done.exists(), "its TERM trap did not run");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn over_4_mib_is_no_good_answer_and_never_hangs() {
    assert!(matches!(finish("head -c 5000000 /dev/zero", 20000), Out::Done(false, _)));
}

#[test]
fn a_command_whose_panel_died_ends_at_the_fuse_all_the_same() {
    let dir = std::env::temp_dir().join(format!("tabrail-ci-fuse-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pid = dir.join("pid");
    let job = Job::start(&format!("echo $$ > {}; exec sleep 600", pid.display()), Duration::from_secs(1)).unwrap();
    let child = wait_for(&pid);
    std::mem::forget(job); // as a panel ended by a signal: no drop, no kill
    let until = Instant::now() + Duration::from_secs(10);
    while alive(&child) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!alive(&child), "the command outlived its panel's limit and the fuse");
    let _ = std::fs::remove_dir_all(&dir);
}
