//! settings/file.rs: the file's path and its lines (rows.rs and env.rs: tests/rows.rs, the page: tests/page.rs).
use super::{env::Env, file::{from_vars, path, File}, rows::{value, ROWS}};
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

mod file;
mod page;
mod rows;
mod theme;

struct Made(std::cell::RefCell<Vec<PathBuf>>); // the test's folders, removed when its thread ends
impl Drop for Made {
    fn drop(&mut self) {
        self.0.borrow().iter().for_each(|d| { let _ = fs::remove_dir_all(d); });
    }
}
thread_local! { static MADE: Made = Made(Default::default()); }

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tabrail-settings-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    MADE.with(|m| m.0.borrow_mut().push(dir.clone()));
    dir
}

pub fn file_with(text: &str, name: &str) -> (File, PathBuf) {
    let p = scratch(name).join("tabrail/settings");
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, text).unwrap();
    (File::load(Some(p.clone())), p)
}

pub fn env(jq: bool, lazygit: bool, hook: bool) -> Env {
    Env { jq, lazygit, hook, dir: "/t".into(), options: vec![("@tabrail_ci", Some("ci-cmd".into())), ("@tabrail_git", None)] }
}

#[test]
fn the_path_is_xdg_first_then_home_and_an_empty_one_is_none() {
    assert_eq!(path(Some("/x"), Some("/h")), Some("/x/tabrail/settings".into()));
    assert_eq!(path(None, Some("/h")), Some("/h/.config/tabrail/settings".into()));
    assert_eq!(path(Some(""), Some("/h")), Some("/h/.config/tabrail/settings".into()), "XDG_CONFIG_HOME set empty is unset");
    assert_eq!(from_vars(Some("/t/s"), Some("/x"), Some("/h")), Some("/t/s".into()), "TABRAIL_SETTINGS names the file and wins");
    assert_eq!(from_vars(Some(""), Some("/x"), Some("/h")), Some("/x/tabrail/settings".into()), "an empty one is none: XDG_CONFIG_HOME then");
    assert_eq!(from_vars(None, None, Some("/h")), Some("/h/.config/tabrail/settings".into()));
    assert_eq!(from_vars(None, Some(""), None), None);
    assert_eq!((path(None, None), path(Some(""), Some(""))), (None, None));
}

#[test]
fn the_last_line_of_a_key_wins_and_blanks_and_a_cr_are_nothing() {
    let (f, _) = file_with("push once\n  push\tallowed  \r\ngate off\r\n# menu off\nmenu\nreview  off   x\n", "get");
    assert_eq!((f.get("push"), f.get("gate"), f.get("menu"), f.get("review"), f.get("merge")), (Some("allowed"), Some("off"), Some(""), Some("off   x"), None));
}

#[test]
fn a_missing_file_is_every_default_and_no_file_is_made_by_reading() {
    let p = scratch("none").join("tabrail/settings");
    let f = File::load(Some(p.clone()));
    assert_eq!(f.get("gate"), None);
    assert!(!p.exists() && !p.parent().unwrap().exists());
    for row in &ROWS {
        assert!(["on", "blocked", "dots", "catppuccin-mocha", "catppuccin-latte", "off"].contains(&value(&f, row)), "{}", row.key);
    }
}

#[test]
fn a_write_makes_the_folder_keeps_every_other_line_and_changes_the_keys_line_in_place() {
    let p = scratch("write").join("a/tabrail/settings");
    let mut f = File::load(Some(p.clone()));
    f.set("menu", "off").unwrap();
    assert_eq!(fs::read_to_string(&p).unwrap(), "menu off\n");
    let text = "# mine\nproject org-a/repo-a allowed blocked\nfuture-key 1 2\nmenu on\n\ngate on\nmenu maybe\n";
    fs::write(&p, text).unwrap();
    let mut f = File::load(Some(p.clone()));
    f.set("menu", "off").unwrap();
    f.set("review", "off").unwrap();
    assert_eq!(fs::read_to_string(&p).unwrap(), text.replace("menu maybe", "menu off") + "review off\n", "the winning line is the one written, the rest kept");
    assert_eq!(f.get("menu"), Some("off"));
    assert_eq!(fs::read_dir(p.parent().unwrap()).unwrap().count(), 1, "no temporary file left");
}

#[test]
fn a_write_that_fails_leaves_the_file_and_what_it_holds_as_they_were() {
    let (mut f, p) = file_with("menu on\n", "fail");
    let dir = p.parent().unwrap();
    fs::set_permissions(dir, fs::Permissions::from_mode(0o555)).unwrap();
    let writable = fs::write(dir.join("probe"), "").is_ok(); // root is not stopped by a mode
    let failed = f.set("menu", "off");
    fs::set_permissions(dir, fs::Permissions::from_mode(0o755)).unwrap();
    let _ = fs::remove_file(dir.join("probe"));
    if !writable {
        assert!(failed.is_err() && f.get("menu") == Some("on") && fs::read_to_string(&p).unwrap() == "menu on\n");
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1, "no temporary file left");
    }
    let blocker = scratch("under-a-file").join("f");
    fs::write(&blocker, "").unwrap();
    let mut f = File::load(Some(blocker.join("tabrail/settings")));
    assert!(f.set("gate", "off").is_err() && f.get("gate").is_none());
    assert!(File::load(None).set("gate", "off").is_err());
}
