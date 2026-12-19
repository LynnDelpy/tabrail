//! ci/job.rs: a command that cleans up after TERM gets to.
use super::Job;
use std::time::{Duration, Instant};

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
