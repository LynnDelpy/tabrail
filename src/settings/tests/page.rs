//! settings.rs and page.rs: the keys of the page and the lines it draws, on a file in a folder of the test's own.
use super::{env, file_with};
use crate::{input::keys::Key, settings::{page::lines, Page}};
use std::fs;

fn page(text: &str, name: &str, env: crate::settings::env::Env) -> (Page, std::path::PathBuf) {
    let (file, path) = file_with(text, name);
    (Page { file, env, at: 0, failed: None }, path)
}

fn keys(p: &mut Page, ks: &[Key]) -> Vec<bool> {
    ks.iter().map(|k| p.key(*k)).collect()
}

fn text(p: &Page) -> String {
    lines(p, 79).join("\n")
}

#[test]
fn the_selection_walks_the_eleven_rows_and_stops_at_both_ends() {
    let (mut p, _) = page("", "walk", env(true, true, true));
    keys(&mut p, &[Key::Up, Key::Down]); // j and k come in as these (input/keys.rs)
    assert_eq!(p.at, 1);
    keys(&mut p, &[Key::Down; 13]);
    assert_eq!(p.at, 10);
    keys(&mut p, &[Key::ArrowUp, Key::Up, Key::Char('x'), Key::Left]);
    assert_eq!(p.at, 8);
}

#[test]
fn q_and_esc_leave_and_nothing_else_does() {
    let (mut p, _) = page("", "leave", env(true, true, true));
    assert_eq!(keys(&mut p, &[Key::Char('q'), Key::Esc, Key::Enter, Key::Char('Q'), Key::Down]), [true, true, false, false, false]);
}

#[test]
fn enter_switches_a_feature_cycles_a_value_and_writes_the_file() {
    let (mut p, path) = page("# kept\n", "switch", env(true, true, true));
    keys(&mut p, &[Key::Down, Key::Down, Key::Down, Key::Enter]); // Chat menu
    assert_eq!(fs::read_to_string(&path).unwrap(), "# kept\nmenu off\n");
    keys(&mut p, &[Key::Char(' ')]);
    assert_eq!(fs::read_to_string(&path).unwrap(), "# kept\nmenu on\n", "Space too, and back on");
    keys(&mut p, &[Key::Up, Key::Up, Key::Enter, Key::Enter, Key::Enter, Key::Enter]); // the push default, four times
    assert_eq!(fs::read_to_string(&path).unwrap(), "# kept\nmenu on\npush once\n", "blocked, once, allowed, blocked, once");
}

#[test]
fn a_row_that_needs_something_cannot_be_switched_and_makes_no_file() {
    let (mut p, path) = page("", "needs", env(false, false, true));
    fs::remove_file(&path).unwrap();
    keys(&mut p, &[Key::Enter, Key::Down, Key::Down, Key::Down, Key::Down, Key::Enter]); // Push gate, Review
    assert!(!path.exists() && p.failed.is_none());
    let shown = text(&p);
    assert!(shown.contains("needs lazygit") && shown.contains("To fix: install lazygit"), "{shown}");
}

#[test]
fn a_failed_write_is_said_on_its_row_and_the_page_still_shows_the_old_value() {
    let (mut p, path) = page("menu on\n", "fail-page", env(true, true, true));
    let dir = path.parent().unwrap().to_path_buf();
    fs::remove_file(&path).unwrap();
    fs::remove_dir(&dir).unwrap();
    fs::write(&dir, "").unwrap(); // a file where the folder belongs: no write can succeed, whoever runs this
    keys(&mut p, &[Key::Down, Key::Down, Key::Down, Key::Enter]);
    let shown = text(&p);
    assert!(shown.contains("write failed") && shown.lines().any(|l| l.contains("Chat menu") && l.contains("on") && l.contains("write failed")), "{shown}");
    keys(&mut p, &[Key::Down]);
    assert!(!text(&p).contains("write failed"), "gone with the next key");
}

#[test]
fn the_page_draws_the_rows_the_options_and_the_notice_in_the_width_it_has() {
    let (p, _) = page("gate off\nreview maybe\n", "draw", env(true, true, true));
    let shown = text(&p);
    for want in ["tabrail settings", "Push gate", "off", "push default", "blocked", "merge default", "Chat menu", "Review", "@tabrail_ci", "ci-cmd",
                 "@tabrail_git", "not set", "not a security boundary", "q or Esc close"] {
        assert!(shown.contains(want), "{want}: {shown}");
    }
    assert_eq!(shown.lines().filter(|l| l.contains("> ")).count(), 1, "one selected row");
    assert!(lines(&p, 30).iter().all(|l| l.replace("\x1b[7m", "").replace("\x1b[0m", "").chars().count() <= 30), "cut to the width");
}

#[test]
fn a_gate_without_its_hook_says_so_and_the_command_that_fixes_it() {
    let (p, _) = page("", "hook", env(true, true, false));
    let shown = text(&p);
    assert!(shown.contains("needs hook in settings.json") && shown.contains("To fix: run /t/tabrail-gate setup"), "{shown}");
    let (p, _) = page("", "hook-on", env(true, true, true));
    assert!(text(&p).lines().any(|l| l.contains("Push gate") && l.contains("on")) && !text(&p).contains("needs"));
}

#[test]
fn the_page_fits_the_popup_in_its_worst_case_and_shows_the_last_rows() {
    // The worst case is the gate row selected with jq and the hook both missing (two `To fix:` lines): one more row and settings.rs's truncate cuts the line of keys.
    // The popup's height is read from tabrail-settings itself (`-h N`, two of them its border): raise it there before adding a row.
    let full = crate::settings::env::Env { options: crate::settings::env::OPTIONS.map(|n| (n, None)).to_vec(), ..env(false, true, false) }; // every option the page lists
    let (lines, h) = (lines(&page("marks shapes\n", "fits", full).0, 79), include_str!("../../../tabrail-settings").split("-h ").nth(1).and_then(|s| s.split_whitespace().next()?.parse::<usize>().ok()).unwrap());
    assert_eq!(lines.len() + 2, h, "no row of slack: {} lines and the border in a popup of {h}: {lines:?}", lines.len());
    assert!(lines.iter().any(|l| l.starts_with("  Status marks") && l.trim_end().ends_with("shapes")) && lines.iter().any(|l| l.starts_with("  Notify") && l.trim_end().ends_with("off")), "{lines:?}");
}
