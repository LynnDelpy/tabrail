//! settings/file.rs, what a write keeps and what it refuses: a link, a file that is not UTF-8 or cannot be read, a hand edit made since it was read.
use super::{file_with, scratch};
use crate::{input::keys::Key, settings::{file::File, rows::{value, ROWS}}};
use std::{fs, os::unix::fs::{symlink, PermissionsExt}};

#[test]
fn a_write_goes_through_a_link_to_the_file_and_keeps_its_mode() {
    let dir = scratch("link");
    fs::create_dir_all(dir.join("repo")).unwrap();
    fs::write(dir.join("repo/settings"), "# mine\n").unwrap();
    fs::set_permissions(dir.join("repo/settings"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::create_dir_all(dir.join("cfg/tabrail")).unwrap();
    symlink(dir.join("repo/settings"), dir.join("cfg/tabrail/settings")).unwrap();
    File::load(Some(dir.join("cfg/tabrail/settings"))).set("menu", "off").unwrap();
    assert!(fs::symlink_metadata(dir.join("cfg/tabrail/settings")).unwrap().file_type().is_symlink(), "still a link");
    assert_eq!(fs::read_to_string(dir.join("repo/settings")).unwrap(), "# mine\nmenu off\n");
    assert_eq!(fs::metadata(dir.join("repo/settings")).unwrap().permissions().mode() & 0o777, 0o600);
}

#[test]
fn a_file_that_is_not_utf8_or_cannot_be_read_is_never_written() {
    let dir = scratch("locked");
    fs::create_dir_all(dir.join("tabrail")).unwrap();
    let p = dir.join("tabrail/settings");
    fs::write(&p, b"# caf\xe9\nmenu on\n").unwrap();
    let mut f = File::load(Some(p.clone()));
    assert_eq!(f.get("menu"), Some("on"), "read as far as it goes");
    assert!(f.set("menu", "off").is_err());
    assert_eq!(fs::read(&p).unwrap(), b"# caf\xe9\nmenu on\n", "not one byte changed");
    let (q, _) = (dir.join("tabrail/dir"), fs::create_dir(dir.join("tabrail/dir")).unwrap());
    assert!(File::load(Some(q)).set("menu", "off").is_err(), "a folder where the file belongs: unreadable, not empty");
}

#[test]
fn a_write_keeps_what_another_writer_put_there_since_this_one_read() {
    let (mut f, p) = file_with("menu on\n", "stale");
    fs::write(&p, "menu on\nproject org-a/repo-a allowed blocked\n").unwrap();
    f.set("review", "off").unwrap();
    assert_eq!(fs::read_to_string(&p).unwrap(), "menu on\nproject org-a/repo-a allowed blocked\nreview off\n");
    assert_eq!((f.get("review"), f.get("menu")), (Some("off"), Some("on")));
}

#[test]
fn a_last_line_without_a_newline_is_read_and_written_whole() {
    let (mut f, p) = file_with("push once\nmerge allowed", "nonewline");
    assert_eq!((f.get("push"), f.get("merge")), (Some("once"), Some("allowed")));
    f.set("push", "blocked").unwrap();
    assert_eq!(fs::read_to_string(&p).unwrap(), "push blocked\nmerge allowed\n");
}

#[test]
fn a_blank_is_a_space_a_tab_or_a_cr_and_nothing_else() {
    let (f, _) = file_with("gate\u{a0}off\nmenu\roff\r\nreview\x0boff\npush  \t once \t\n", "blanks");
    assert_eq!((f.get("gate"), f.get("review"), f.get("menu"), f.get("push")), (None, None, Some("off"), Some("once")),
               "a no-break space or a form feed joins the word, a CR between words parts it, as bash's read does with its IFS");
}

#[test]
fn project_reads_the_fixture_of_the_shell_test_as_settings_project_does() {
    // test/tabrail-settings-test-more: the same lines, and the answers its `pr` checks pin for the bash reader
    let (f, _) = file_with("push once\n  push\tallowed  \r\ngate off\r\nmenu maybe\nreview  off   \n# note\nproject org-a/repo-a once once\nproject org-a/repo-a allowed blocked\r\n\
                            project org-c/repo-c maybe once\nfuture-key 7\ngate\u{a0}on\n", "project");
    let p = |url, kind| f.project(url, kind);
    assert_eq!([p("org-a/repo-a", "push"), p("org-a/repo-a", "merge")], [Some("allowed"), Some("blocked")], "the last line of the URL decides, a CR is no part of it");
    assert_eq!([p("org-c/repo-c", "push"), p("org-c/repo-c", "merge")], [None, Some("once")], "a junk value is none, the other kind stands");
    assert_eq!([p("org-x/y", "push"), p("org-a/repo-a", "both"), p("ORG-A/repo-a", "push")], [None, None, None], "another URL, another kind, another case");
    assert_eq!(file_with("project u allowed\nproject v\n", "short").0.project("u", "merge"), None, "a line with no merge value has none");
}

#[test]
fn the_line_of_a_row_that_is_gone_is_kept_as_it_is_by_a_write_and_the_page_reads_as_without_it() {
    // look story 6 took the `Agents list` row out: a file that still has `agents off` or `agents on` changes nothing and loses neither line
    let (file, path) = file_with("# kept\nagents off\nmenu on\nagents on\n", "gone-row");
    let mut p = crate::settings::Page { file, env: super::env(true, true, true), at: 0, failed: None };
    let (bare, _) = file_with("menu on\n", "gone-row-bare");
    assert_eq!(ROWS.iter().map(|r| value(&p.file, r)).collect::<Vec<_>>(), ROWS.iter().map(|r| value(&bare, r)).collect::<Vec<_>>());
    assert!(ROWS.iter().all(|r| r.key != "agents") && crate::settings::page::lines(&p, 79).iter().all(|l| !l.contains("Agents")));
    [Key::Down, Key::Down, Key::Down, Key::Enter].map(|k| p.key(k)); // Chat menu
    assert_eq!(fs::read_to_string(&path).unwrap(), "# kept\nagents off\nmenu off\nagents on\n");
}
