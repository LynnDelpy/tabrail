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
