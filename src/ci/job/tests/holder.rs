//! ci/job.rs: a process the command leaves behind that holds its output stream (an ssh master) is no stall.
use super::{alive, finish, wait_for};
use std::time::{Duration, Instant};

#[test]
fn the_answer_comes_soon_after_the_end_though_a_process_holds_the_stream_and_that_one_is_stopped() {
    let dir = std::env::temp_dir().join(format!("tabrail-ci-hold-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pid = dir.join("pid");
    let command = format!("sleep 60 & echo $! > {}; echo done", pid.display());
    let at = Instant::now();
    assert!(matches!(finish(&command, 30_000), crate::ci::job::Out::Done(true, t) if t == "done\n"), "its end and what it printed");
    assert!(at.elapsed() < Duration::from_secs(3), "not at its limit, not at the sleep's end: {:?}", at.elapsed());
    let holder = wait_for(&pid);
    let until = Instant::now() + Duration::from_secs(5);
    while alive(&holder) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!alive(&holder), "the one in its group is stopped with it");
    let _ = std::fs::remove_dir_all(&dir);
}
