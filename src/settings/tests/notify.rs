//! The `Notify` row (rows.rs, read by the hub: hub/notify.rs): its list, its default, and `needs notify-send` for the value `desktop` alone.
use super::{env, file_with};
use crate::{hub::notify::NAMES, input::keys::Key, settings::{env::Env, page::lines, rows::{lacks, next, Kind, ROWS}, Page}};

fn page(text: &str, env: Env, at: usize) -> Page {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0); // tests run in parallel: a folder each
    Page { file: file_with(text, &format!("notify-row-{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))).0, env, at, failed: None }
}
fn row(p: &Page) -> String {
    let plain = |l: &String| l.replace("\x1b[7m", "").replace("\x1b[0m", "").trim_start_matches(['>', ' ']).split_whitespace().collect::<Vec<_>>().join(" ");
    lines(p, 79).iter().find(|l| l.contains("Notify")).map(plain).unwrap_or_default()
}
fn bare() -> Env {
    Env { notify_send: false, ..env(true, true, true) }
}

#[test]
fn the_row_is_the_last_one_a_choice_of_the_hubs_deliveries_and_off_by_default() {
    let r = ROWS.last().unwrap();
    assert!(r.key == "notify" && r.label == "Notify" && matches!(r.kind, Kind::Choice(all) if all == NAMES) && ROWS.len() == 11);
    assert_eq!(row(&page("", env(true, true, true), 0)), "Notify off");
    assert_eq!(row(&page("notify loud\n", bare(), 0)), "Notify off", "a word the row does not know reads as its default");
    assert_eq!(NAMES.iter().map(|n| next(r, n)).collect::<Vec<_>>(), ["message", "bell", "desktop", "off"], "it cycles through every delivery");
}

#[test]
fn only_the_value_desktop_needs_notify_send_and_the_row_stays_switchable() {
    for (text, want) in [("notify message\n", "Notify message"), ("notify bell\n", "Notify bell"), ("notify desktop\n", "Notify desktop needs notify-send")] {
        assert_eq!(row(&page(text, bare(), 0)), want, "{text:?}");
    }
    assert_eq!(row(&page("notify desktop\n", env(true, true, true), 0)), "Notify desktop", "with the tool it is a plain value");
    let mut p = page("notify desktop\n", bare(), 10);
    assert!(lines(&p, 79).iter().any(|l| l == " To fix: install notify-send (libnotify)"), "the selected row says how");
    p.key(Key::Enter);
    assert_eq!(row(&p), "Notify off", "Enter leaves it: a missing tool does not hold the row");
    assert!(lines(&page("notify bell\n", bare(), 10), 79).iter().all(|l| !l.contains("To fix")));
}

#[test]
fn nothing_else_lacks_it() {
    for r in ROWS.iter().filter(|r| r.key != "notify") {
        assert!(lacks(r, &bare(), "desktop").is_empty(), "{}", r.key);
    }
    assert!(lacks(ROWS.last().unwrap(), &bare(), "message").is_empty() && lacks(ROWS.last().unwrap(), &env(true, true, true), "desktop").is_empty());
}
