//! ci/open.rs and open/read.rs: what stops reads of a run that is over, a log scrolled back, a failing log, arguments that are no shell.
use super::{open, run, settle};
use crate::ci::open::Open;
use crate::input::keys::Key;

#[test]
fn a_run_that_is_over_is_tried_three_times_and_no_more_when_its_read_keeps_failing() {
    let log = std::env::temp_dir().join(format!("tabrail-open-tries-{}", std::process::id()));
    let mut o = open("failed", &format!("echo x >> {}; exit 1", log.display()));
    let r = run("failed", "https://ci.example/1");
    for now in (0..10).map(|i| 1000 + i * 5) {
        settle(&mut o, &[&r], now);
    }
    assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 3, "not one every 5 s for as long as it is open");
    assert_eq!(o.feeds[0].failed, Some("the command failed"));
    let _ = std::fs::remove_file(&log);
}

#[test]
fn a_log_scrolled_back_stands_still_and_one_at_its_end_follows() {
    let log = std::env::temp_dir().join(format!("tabrail-open-back-{}", std::process::id()));
    let (mut o, r) = (open("running", &format!("echo x >> {}; seq -f 'line %g' 1 $(wc -l < {})", log.display(), log.display())), run("running", "https://ci.example/1"));
    o.key(Key::Char('l'));
    settle(&mut o, &[&r], 1000);
    assert_eq!(o.text, ["line 1"]);
    settle(&mut o, &[&r], 1005);
    assert_eq!(o.text.len(), 2, "at its end: it follows");
    o.back = 1;
    settle(&mut o, &[&r], 1010);
    assert_eq!(o.text.len(), 2, "scrolled back: it stands still, the lines read stay where they are");
    o.back = 0;
    settle(&mut o, &[&r], 1015);
    assert_eq!(o.text.len(), 4, "and at the end again, the next read has what came meanwhile");
    let _ = std::fs::remove_file(&log);
}

#[test]
fn a_failing_log_read_is_marked_in_the_log_view_with_what_was_read_kept() {
    let flag = std::env::temp_dir().join(format!("tabrail-open-logfail-{}", std::process::id()));
    let (mut o, r) = (open("running", &format!("if [ -e {} ]; then exit 2; fi; echo kept", flag.display())), run("running", "https://ci.example/1"));
    o.key(Key::Char('l'));
    settle(&mut o, &[&r], 1000);
    std::fs::write(&flag, "").unwrap();
    settle(&mut o, &[&r], 1005);
    assert_eq!((o.text.clone(), o.feeds[1].failed, o.feeds[1].at), (vec!["kept".to_string()], Some("the command failed"), 1000));
    assert!(o.feeds[0].failed.is_none(), "the stages' view is not marked");
    let _ = std::fs::remove_file(&flag);
}

#[test]
fn the_url_and_the_commands_words_reach_the_program_one_by_one_never_as_a_shell_string() {
    let out = std::env::temp_dir().join(format!("tabrail-open-argv-{}", std::process::id()));
    let url = "https://ci.example/x;touch$IFS$LOG?a='\"&b|c`d`";
    let script = format!("printf '%s\\n' \"$#\" \"$1\" \"$2\" \"$3\" > {}", out.display());
    let r = run("running", url);
    let words = ["sh", "-c", script.as_str(), "sh", ";touch", "$(x)"].map(String::from).to_vec();
    let mut o = Open::new(r.clone(), Some(words));
    settle(&mut o, &[&r], 1000);
    let got: Vec<String> = std::fs::read_to_string(&out).unwrap().lines().map(String::from).collect();
    assert_eq!(got, ["4", ";touch", "$(x)", "detail"], "two words of the option, the verb, and the URL as the fourth");
    let _ = std::fs::remove_file(&out);
}
