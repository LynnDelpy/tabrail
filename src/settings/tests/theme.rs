//! The four theme rows (rows.rs, read by theme.rs): their defaults, notes and lists on the page.
use super::{env, file_with};
use crate::settings::{page::lines, rows::{Kind, ROWS}, Page};

fn row(text: &str, label: &str) -> Option<String> {
    let (file, _) = file_with(text, "theme-rows");
    let page = Page { file, env: env(true, true, true), at: 0, failed: None };
    lines(&page, 79).iter().find(|l| l.starts_with(&format!("  {label}"))).map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
}

#[test]
fn the_page_shows_the_theme_rows_with_their_defaults_and_when_they_apply() {
    assert_eq!(row("", "Theme").as_deref(), Some("Theme catppuccin-mocha after a restart"));
    assert_eq!(row("", "Light theme").as_deref(), Some("Light theme catppuccin-latte when Auto is on"));
    assert_eq!(row("", "Dark theme").as_deref(), Some("Dark theme catppuccin-mocha when Auto is on"));
    assert_eq!(row("", "Auto switch").as_deref(), Some("Auto switch off after a restart"), "off by default: no setting is today's colours");
    assert_eq!(row("theme tokyo-night\nauto-theme on\nlight-theme gruvbox\ndark-theme terminal\n", "Dark theme").as_deref(), Some("Dark theme terminal when Auto is on"));
    assert_eq!(row("theme nowhere\nauto-theme maybe\n", "Theme").as_deref(), Some("Theme catppuccin-mocha after a restart"), "a name the row does not know reads as its default");
    assert_eq!(row("auto-theme maybe\n", "Auto switch").as_deref(), Some("Auto switch off after a restart"));
}

#[test]
fn every_theme_row_is_a_choice_that_cycles_and_needs_nothing() {
    for key in ["theme", "light-theme", "dark-theme", "auto-theme"] {
        let r = ROWS.iter().find(|r| r.key == key).unwrap();
        assert!(matches!(r.kind, Kind::Choice(all) if all.len() >= 2) && r.needs.is_empty() && !r.note.is_empty(), "{key}");
    }
}

#[test]
fn the_rows_lists_are_the_themes_there_are_and_each_first_is_what_the_loader_uses_with_no_line() {
    use crate::theme::{resolve, table, Bg, THEMES};
    let mut names: Vec<&str> = THEMES.iter().map(|t| t.0).collect();
    names.sort();
    for (key, first) in [("theme", "catppuccin-mocha"), ("light-theme", "catppuccin-latte"), ("dark-theme", "catppuccin-mocha")] {
        let Kind::Choice(all) = ROWS.iter().find(|r| r.key == key).unwrap().kind else { panic!("{key}") };
        let mut got = all.to_vec();
        got.sort();
        assert_eq!((got, all[0]), (names.clone(), first), "{key}");
    }
    let on = |bg| resolve(&|k| (k == "auto-theme").then(|| "on".to_string()), "", &|| bg).0;
    assert_eq!((on(Bg::Light), on(Bg::Dark), resolve(&|_| None, "", &|| Bg::Light).0), (table(THEMES[1].1), table(THEMES[0].1), table(THEMES[0].1)), "no line: latte, mocha, and with Auto off mocha");
}

#[test]
fn the_notes_of_the_theme_rows_start_in_one_column_whatever_the_length_of_the_value() {
    let (file, _) = file_with("", "theme-notes");
    let page = Page { file, env: env(true, true, true), at: 0, failed: None };
    let at = |label: &str, note: &str| lines(&page, 79).iter().find(|l| l.starts_with(&format!("  {label}"))).and_then(|l| l.find(note)).unwrap();
    assert_eq!([at("Theme", "after"), at("Light theme", "when"), at("Dark theme", "when"), at("Auto switch", "after")], [at("Theme", "after"); 4]);
}
