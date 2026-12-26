//! settings/file.rs, what a write keeps and what it refuses: a link, a file that is not UTF-8 or cannot be read, a hand edit made since it was read.
use super::{file_with, scratch};
use crate::settings::file::File;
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
