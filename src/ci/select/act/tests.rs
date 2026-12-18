//! ci/select/act.rs: `r`, `c` and the answer, on the list and on an open run, with a real command (`sh`) that logs what it was given.
use super::Select;

mod more;
use crate::ci::{parse::parse, runs::Run};
use crate::input::keys::Key;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(super) fn rows() -> Vec<Run> {
    parse("a\trepo-a\tmain\ts\t1\tfailed\thttps://ci.example/a\nb\trepo-b\tmain\ts\t1\trunning\thttps://ci.example/b\n")
}

pub(super) fn log(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("tabrail-act-{name}-{}", std::process::id()))
}

/// A panel that read `@tabrail_ci_ctl` as `sh -c 'echo "$1 $2" >> LOG; echo said'`: the program's arguments are the verb and the URL.
pub(super) fn select(log: &Path) -> Select {
    let mut s = Select::new(true);
    s.width = 60;
    s.cmd = Some(Some(["sh", "-c", &format!("echo \"$1 $2\" >> {}; echo said", log.display()), "sh"].map(String::from).to_vec()));
    s
}

pub(super) fn keys(s: &mut Select, r: &[Run], k: Vec<Key>) {
    s.input(k, &r.iter().collect::<Vec<_>>());
}

pub(super) fn finish(s: &mut Select, r: &[Run]) {
    let until = Instant::now() + Duration::from_secs(10);
    while s.ctl.running() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
        keys(s, r, vec![]);
    }
}

pub(super) fn calls(log: &Path) -> Vec<String> {
    std::fs::read_to_string(log).unwrap_or_default().lines().map(String::from).collect()
}

#[test]
fn r_on_a_failed_run_runs_the_verb_and_the_url_once_and_its_last_line_is_the_message() {
    let (r, l) = (rows(), log("r"));
    let mut s = select(&l);
    keys(&mut s, &r, vec![Key::Char('r')]);
    assert_eq!(s.ctl.line().as_deref(), Some("restarting repo-a main…"));
    finish(&mut s, &r);
    assert_eq!((calls(&l), s.ctl.line().as_deref(), s.ctl.ended), (["rerun https://ci.example/a"].map(String::from).to_vec(), Some("said"), true));
    let _ = std::fs::remove_file(&l);
}

#[test]
fn c_asks_first_and_only_y_runs_it_any_other_key_cancels_and_is_used_for_nothing_else() {
    let (r, l) = (rows(), log("c"));
    let mut s = select(&l);
    keys(&mut s, &r, vec![Key::Down, Key::Char('c')]);
    assert_eq!(s.ctl.line().as_deref(), Some("stop repo-b main? y/n"));
    keys(&mut s, &r, vec![Key::Char('x')]); // any key cancels it
    assert!(s.ctl.line().is_none());
    for no in [Key::Char('n'), Key::Char('\u{1b}'), Key::Up] {
        keys(&mut s, &r, vec![Key::Char('c'), no]); // asked, and answered with something else
        assert!(s.ctl.line().is_none(), "{no:?}");
    }
    assert!(calls(&l).is_empty() && s.at == 1, "nothing ran, and the Up that cancelled did not move");
    keys(&mut s, &r, vec![Key::Char('c'), Key::Char('y')]);
    finish(&mut s, &r);
    assert_eq!(calls(&l), ["cancel https://ci.example/b"]);
    let _ = std::fs::remove_file(&l);
}

#[test]
fn wrong_state_busy_no_option_and_a_lost_hub_each_say_so_and_run_nothing_more() {
    let (r, l) = (rows(), log("w"));
    let mut s = select(&l);
    keys(&mut s, &r, vec![Key::Char('c')]);
    assert_eq!(s.ctl.line().as_deref(), Some("repo-a main: already failed"));
    keys(&mut s, &r, vec![Key::Char('r'), Key::Char('r')]);
    assert_eq!(s.ctl.line().as_deref(), Some("busy: repo-a main"));
    finish(&mut s, &r);
    assert_eq!(calls(&l).len(), 1);
    (s.cmd, s.ctl) = (Some(None), Default::default());
    keys(&mut s, &r, vec![Key::Char('r')]);
    assert_eq!(s.ctl.line().as_deref(), Some("no @tabrail_ci_ctl (README)"));
    s.cmd = None;
    keys(&mut s, &r, vec![Key::Char('r')]);
    assert_eq!(s.ctl.line().as_deref(), Some("tmux did not answer"));
    let _ = std::fs::remove_file(&l);
}
