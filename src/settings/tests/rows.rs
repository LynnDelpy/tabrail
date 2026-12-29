//! settings/rows.rs and env.rs: what a row reads and writes, what it needs, what the machine is asked.
use super::{env, file_with, scratch};
use crate::settings::{env::{claude_settings, find_on, hooked, Env, HOOK}, rows::{missing, next, value, ROWS}};
use std::{fs, os::unix::fs::PermissionsExt};

#[test]
fn a_value_the_row_does_not_know_reads_as_its_default_and_a_key_cycles() {
    let (f, _) = file_with("gate maybe\npush ALLOWED\nmerge once\nmenu off\n", "junk");
    let read = |k: &str| value(&f, ROWS.iter().find(|r| r.key == k).unwrap());
    assert_eq!((read("gate"), read("push"), read("merge"), read("menu"), read("review")), ("on", "blocked", "once", "off", "on"));
    let (push, menu) = (&ROWS[1], &ROWS[3]);
    assert_eq!(["blocked", "once", "allowed", "blocked"].map(|v| next(push, v)), ["once", "allowed", "blocked", "once"]);
    assert_eq!((next(menu, "on"), next(menu, "off"), next(push, "junk")), ("off", "on", "once"));
}

#[test]
fn status_marks_is_a_choice_of_its_own_list_and_the_look_reads_what_the_page_does() {
    let marks = ROWS.iter().find(|r| r.key == "marks").unwrap();
    assert_eq!(crate::look::KEY, marks.key, "the page writes the key the look reads");
    for (text, shown, shapes) in [("", "dots", false), ("marks shapes\n", "shapes", true), ("marks dots\n", "dots", false), ("marks SHAPES\n", "dots", false),
                                  ("marks shapes x\n", "dots", false), ("marks\n", "dots", false), ("marks shapes\r\nmarks dots\n", "dots", false), ("marks dots\n marks\tshapes \n", "shapes", true)] {
        let (f, _) = file_with(text, "marks");
        assert_eq!((value(&f, marks), crate::look::shapes(&f)), (shown, shapes), "{text:?}");
    }
    assert_eq!((next(marks, "dots"), next(marks, "shapes"), next(marks, "junk")), ("shapes", "dots", "shapes"));
    assert!(missing(marks, &env(false, false, false)).is_empty(), "a look lacks nothing on the machine");
}

#[test]
fn agents_list_is_a_feature_on_by_default_and_the_look_reads_what_the_page_does() {
    let row = ROWS.iter().find(|r| r.key == "agents").unwrap();
    assert_eq!(crate::look::AGENTS, row.key, "the page writes the key the look reads");
    for (text, shown, on) in [("", "on", true), ("agents off\n", "off", false), ("agents on\n", "on", true), ("agents OFF\n", "on", true), ("agents\n", "on", true),
                              ("agents off\nagents on\n", "on", true), ("agents on\r\nagents off\r\n", "off", false), (" agents\toff \n", "off", false)] {
        let (f, _) = file_with(text, "agents");
        assert_eq!((value(&f, row), crate::look::agents(&f, None)), (shown, on), "{text:?}");
    }
    assert_eq!((next(row, "on"), next(row, "off")), ("off", "on"));
    assert!(missing(row, &env(false, false, false)).is_empty(), "the list lacks nothing on the machine");
    let (on, off) = (file_with("agents on\n", "force").0, file_with("agents off\n", "force").0);
    for (force, a, b) in [(Some("off"), false, false), (Some("OFF"), true, false), (Some(""), true, false), (Some("on"), true, false), (None, true, false)] {
        assert_eq!((crate::look::agents(&on, force), crate::look::agents(&off, force)), (a, b), "{force:?}: only `off` forces it off, and never on");
    }
}

#[test]
fn a_row_needs_what_the_machine_lacks_and_says_so() {
    let reasons = |e: &Env, i: usize| missing(&ROWS[i], e).into_iter().map(|m| m.0).collect::<Vec<_>>();
    assert_eq!(reasons(&env(false, true, true), 0), ["needs jq"]);
    assert_eq!(reasons(&env(true, true, false), 0), ["needs hook in settings.json"]);
    assert_eq!(reasons(&env(false, true, false), 0), ["needs jq", "needs hook in settings.json"]);
    assert_eq!(missing(&ROWS[0], &env(true, true, false))[0].1, "run /t/tabrail-gate setup");
    assert_eq!((reasons(&env(true, false, true), 4), reasons(&env(true, false, true), 3), reasons(&env(true, true, true), 0)), (vec!["needs lazygit".to_string()], vec![], vec![]));
    assert!(reasons(&env(false, false, false), 1).is_empty(), "a default can be set before its gate works");
}

#[test]
fn find_on_wants_an_executable_file_in_a_folder_of_the_path() {
    let dir = scratch("path");
    fs::write(dir.join("jq"), "").unwrap();
    fs::write(dir.join("lazygit"), "").unwrap();
    fs::set_permissions(dir.join("lazygit"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir(dir.join("sub")).unwrap();
    fs::set_permissions(dir.join("sub"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("/nonexistent::{}", dir.display());
    assert!(find_on("lazygit", &path) && !find_on("jq", &path), "a file that is not executable is not there");
    assert!(!find_on("sub", &path) && !find_on("lazygit", "") && !find_on("lazygit", "/nonexistent"));
}

#[test]
fn the_hook_is_the_entry_that_runs_the_gates_check_and_settings_json_is_claudes_own_folder() {
    assert!(hooked(&format!("{{\"hooks\":{{\"PreToolUse\":[{{\"hooks\":[{{\"command\":\"/x/{HOOK}\"}}]}}]}}}}")) && !hooked("{\"hooks\":{}}"));
    for named in ["Bash(/x/tabrail-gate setup)", "/x/tabrail-gate", "/x/tabrail-gate-check", "tabrail-gate  check", "check tabrail-gate"] {
        assert!(!hooked(&format!("{{\"permissions\":{{\"allow\":[\"{named}\"]}}}}")), "{named} names the gate without its check: not wired");
    }
    assert!(hooked("\"command\": \"/a\\\\ b/tabrail-gate check\""), "setup quotes a path with a blank for the shell, and the text is still there");
    assert_eq!(claude_settings(Some("/c"), Some("/h")), Some("/c/settings.json".into()));
    assert_eq!(claude_settings(None, Some("/h")), Some("/h/.claude/settings.json".into()));
    assert_eq!((claude_settings(Some(""), None), claude_settings(None, Some(""))), (None, None));
}

#[test]
fn every_row_reads_its_own_default_with_no_file_and_the_page_has_no_row_this_does_not_list() {
    let (f, _) = file_with("", "defaults");
    let defaults = [("gate", "on"), ("push", "blocked"), ("merge", "blocked"), ("menu", "on"), ("review", "on"), ("marks", "dots"), ("agents", "on"),
                    ("theme", "catppuccin-mocha"), ("light-theme", "catppuccin-latte"), ("dark-theme", "catppuccin-mocha"), ("auto-theme", "off"), ("notify", "off")];
    assert_eq!(ROWS.iter().map(|r| (r.key, value(&f, r))).collect::<Vec<_>>(), defaults);
}
