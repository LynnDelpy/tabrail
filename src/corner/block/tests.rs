use super::*;
use crate::corner::state::parse;

/// What the screen shows: the colours off.
fn plain(s: &str) -> String {
    let (mut out, mut esc) = (String::new(), false);
    for c in s.chars() {
        match (esc, c) { (_, '\x1b') => esc = true, (true, 'm') => esc = false, (false, c) => out.push(c), _ => {} }
    }
    out
}

fn items(rows: &[(&str, &str, &str)]) -> Vec<Item> {
    parse(&rows.iter().map(|(l, g, t)| format!("{:<6}  {l:<6}  {g:<10}  {t}", "x")).collect::<Vec<_>>().join("\n"))
}

fn row(left: &str, right: &str, width: usize) -> String {
    format!("{left}{}{right}", " ".repeat(width - len(left) - len(right)))
}

#[test]
fn a_third_of_the_window_beside_the_sidebar() {
    assert_eq!(cap(160, "26", false), 40);   // never over MAX
    assert_eq!(cap(100, "26", false), 33);
    assert_eq!(cap(60, "26", false), 20);
    assert!(cap(41, "26", false) < MIN, "no room for one");
    assert_eq!(cap(60, "-", true), 32, "grown: the room beside the sidebar, 26 if it is no number");
    assert_eq!(cap(160, "26", true), MAXBIG);
}

fn list() -> Vec<Item> {
    items(&[("high", "infra", "token expires"), ("normal", "vmConfig", "groups.conf uncommitted"),
            ("normal", "tabrail", "rename group"), ("normal", "x", "four"), ("low", "y", "five"), ("low", "z", "six"),
            ("low", "w", "seven")])
}

#[test]
fn the_small_block_is_three_items_and_the_count_of_the_rest() {
    let (wide, rows) = small(&list(), 40).unwrap();
    let got: Vec<String> = rows.iter().map(|r| plain(r)).collect();
    assert_eq!(wide, 35);
    assert_eq!(got, [row("! token expires", "infra", 35), row("  groups.conf uncommitted", "vmConfig", 35),
                       row("  rename group", "tabrail", 35), "  +4 more".to_string()]);
}

#[test]
fn the_text_is_cut_before_the_tag() {
    let got: Vec<String> = small(&list(), 33).unwrap().1.iter().map(|r| plain(r)).collect();
    assert_eq!(got[1], row("  groups.conf uncommit…", "vmConfig", 33));
    let narrow: Vec<String> = small(&list(), 20).unwrap().1.iter().map(|r| plain(r)).collect();
    assert_eq!(narrow[0], row("! token expi…", "infra", 20));
    assert_eq!(narrow[1], row("  groups.…", "vmConfig", 20));
}

#[test]
fn a_column_is_a_character_not_a_byte() {
    let one = items(&[("normal", "Köniz", "groups.conf uncommitted")]);
    let (wide, rows) = small(&one, 40).unwrap();
    assert_eq!((wide, plain(&rows[0])), (32, row("  groups.conf uncommitted", "Köniz", 32)));
}

#[test]
fn nothing_open_has_no_block() {
    assert!(small(&[], 40).is_none());
}

#[test]
fn the_colours_are_the_levels_and_the_tag() {
    let (_, rows) = small(&list(), 40).unwrap();
    let (dim, tagc, high) = tones();
    assert!(rows[0].starts_with(&format!("{high}! {dim}")) && rows[0].ends_with(&format!("{tagc}infra{OFF}")));
    let low = small(&items(&[("low", "t", "later")]), 40).unwrap().1;
    assert!(low[0].starts_with(&format!("{dim}↓ ")));
}
