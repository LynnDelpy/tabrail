//! ci/open.rs and open/read.rs: a failing or garbled answer, the page hidden, a run that is gone, no command, a URL that is none.
use super::{open, run, settle};
use crate::ci::open::{read::url_ok, Open};

#[test]
fn a_failure_or_garbage_keeps_what_was_read_and_marks_it_a_hang_ends_at_its_limit_by_the_job() {
    let flag = std::env::temp_dir().join(format!("tabrail-open-fail-{}", std::process::id()));
    let script = format!(r#"if [ -e {f} ]; then echo '<html>oops</html>'; exit 0; fi; printf 'build\tpassed\t3\n'"#, f = flag.display());
    let (mut o, r) = (open("running", &script), run("running", "https://ci.example/1"));
    settle(&mut o, &[&r], 1000);
    std::fs::write(&flag, "").unwrap();
    settle(&mut o, &[&r], 1005);
    assert_eq!((o.stages.len(), o.feeds[0].failed, o.feeds[0].at), (1, Some("its output is no stages"), 1000));
    let mut bad = open("running", "exit 3");
    settle(&mut bad, &[&r], 1000);
    assert_eq!((bad.feeds[0].failed, bad.feeds[0].at), (Some("the command failed"), 0));
    let _ = std::fs::remove_file(&flag);
}

#[test]
fn hidden_kills_the_read_and_it_starts_again_when_shown_a_run_gone_stays_open_marked_gone() {
    let mut o = open("running", "sleep 30");
    o.tick(&[], 1000);
    assert!(o.gone && o.fetch.is_some(), "the run is not in the list: gone, and not over, so read once");
    o.hide();
    assert!(o.fetch.is_none());
    o.tick(&[], 1001);
    assert!(o.fetch.is_some(), "shown again: a read at once");
}

#[test]
fn no_command_no_read_and_a_url_that_is_not_one_is_not_given_to_it() {
    let mut o = Open::new(run("running", "https://ci.example/1"), None);
    o.tick(&[], 1000);
    assert!(o.fetch.is_none() && !o.has_cmd());
    let mut bad = Open::new(run("running", "-oProxyCommand=x"), Some(vec!["true".into()]));
    bad.tick(&[], 1000);
    assert!(bad.fetch.is_none() && bad.feeds[0].failed == Some("the run has no URL"));
    for ok in ["http://a.example/x", "https://a.example/1?b=2"] {
        assert!(url_ok(ok), "{ok}");
    }
    for no in ["", "ftp://a", "-o", "https://a b", "https://a\nb", "https://a\x1b[0m", "file:///etc/passwd", "javascript:1"] {
        assert!(!url_ok(no), "{no:?}");
    }
}
