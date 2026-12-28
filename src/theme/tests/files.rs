//! The five theme files: every key once, valid values, and today's bytes for the default.
use crate::theme::{table, text, KEYS, THEMES};

/// Each theme's values in KEYS' order: text current tab busy pin wait done dim dark failed. A copy on purpose: a changed colour fails here.
const TABLES: [(&str, [&str; 10]); 5] = [
    ("catppuccin-mocha", ["cdd6f4", "b4befe", "a6adc8", "f9e2af", "94e2d5", "f38ba8", "a6e3a1", "6c7086", "1e1e2e", "fab387"]),
    ("catppuccin-latte", ["4c4f69", "7287fd", "6c6f85", "df8e1d", "179299", "d20f39", "40a02b", "9ca0b0", "4c4f69", "fe640b"]),
    ("tokyo-night", ["c0caf5", "7aa2f7", "a9b1d6", "e0af68", "7dcfff", "f7768e", "9ece6a", "565f89", "1a1b26", "ff9e64"]),
    ("gruvbox", ["ebdbb2", "83a598", "bdae93", "fabd2f", "8ec07c", "fb4934", "b8bb26", "928374", "282828", "fe8019"]),
    ("terminal", ["ansi:15", "ansi:12", "ansi:7", "ansi:3", "ansi:6", "ansi:1", "ansi:2", "ansi:8", "ansi:0", "ansi:9"]),
];

#[test]
fn every_theme_names_every_key_once_and_its_values_are_the_ones_pinned_here() {
    assert_eq!(THEMES.map(|(n, _)| n), TABLES.map(|(n, _)| n), "the names, default first");
    for (name, want) in TABLES {
        let t = table(text(name).unwrap());
        assert_eq!(t.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), KEYS, "{name}: the keys, once each, in order");
        assert_eq!(t.iter().map(|(_, v)| v.as_str()).collect::<Vec<_>>(), want, "{name}");
        let lines = text(name).unwrap().lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).count();
        assert_eq!(lines, KEYS.len(), "{name}: no line the reader drops");
    }
}

#[test]
fn a_theme_is_hex_except_the_terminals_which_is_the_terminals_own_sixteen() {
    for (name, values) in TABLES {
        assert!(values.iter().all(|v| v.starts_with("ansi:") == (name == "terminal")), "{name}");
    }
    assert!(table("#text 123456\n# dark 000000\n  # tab 123456").is_empty(), "a line that starts with # is a comment, even with a value that would read");
    assert_eq!(table("text 123456\ntab #ABCDEF\nbusy ansi:16\ndim ansi:x\n# dark 000000\ndone 12345\nfailed ff\npin  ansi:5 \nwait"),
               [("text", "123456"), ("tab", "abcdef"), ("pin", "ansi:5")].map(|(k, v)| (k.to_string(), v.to_string())), "a line with no valid value is dropped");
}

/// The table `draw::pick` carried before themes: the default theme must stay these bytes.
fn old(key: &str) -> &'static str {
    match match key { "text" | "current" | "tab" | "busy" | "pin" | "wait" | "done" | "dark" | "failed" => key, "fail" => "wait", _ => "dim" } {
        "text" => "cdd6f4", "current" => "b4befe", "tab" => "a6adc8", "busy" => "f9e2af", "pin" => "94e2d5",
        "wait" => "f38ba8", "done" => "a6e3a1", "dark" => "1e1e2e", "failed" => "fab387", _ => "6c7086",
    }
}

#[test]
fn the_default_theme_is_the_old_palette_for_every_key_the_old_lookup_knew_and_every_one_it_did_not() {
    let (set, warnings) = super::run("", "", crate::theme::Bg::Dark);
    assert!(warnings.is_empty());
    for key in KEYS.into_iter().chain(["fail", "nothing", "", "TEXT", "failed "]) {
        assert_eq!(crate::draw::pick(&set, key), old(key), "{key:?}");
        assert_eq!(crate::draw::pick(&[], key), old(key), "{key:?}: with no set, the default theme's");
    }
}
