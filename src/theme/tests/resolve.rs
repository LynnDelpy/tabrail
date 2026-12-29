//! resolve: the order the colours come in (default theme, chosen theme, `theme.KEY` lines, TABRAIL_PALETTE), Auto's rows and what a bad name or hex does.
use super::{of, run};
use crate::theme::{resolve, Bg::{Dark, Light}, KEYS};
use std::cell::Cell;

#[test]
fn a_named_theme_replaces_every_key_and_the_default_needs_no_line() {
    let (mocha, warnings) = run("", "", Dark);
    assert!(warnings.is_empty() && run("theme catppuccin-mocha\n", "", Dark).0 == mocha && run("theme\n", "", Dark) == (mocha.clone(), vec![]), "an empty value is the default too");
    let (tokyo, warnings) = run("theme tokyo-night\n", "", Dark);
    assert!(warnings.is_empty());
    for key in KEYS {
        assert_ne!(of(&tokyo, key), of(&mocha, key), "{key}");
    }
    assert_eq!((of(&tokyo, "text"), of(&tokyo, "failed")), ("c0caf5", "ff9e64"));
    assert_eq!(of(&run("theme terminal\n", "", Dark).0, "wait"), "ansi:1");
    assert_eq!(of(&run("theme gruvbox\ntheme catppuccin-latte\n", "", Dark).0, "wait"), "d20f39", "the last line of the key");
}

#[test]
fn a_single_colour_line_changes_that_key_over_the_theme_and_a_bad_hex_is_one_warning() {
    let (set, w) = run("theme tokyo-night\ntheme.current ff0000\ntheme.tab #ABCDEF\ntheme.busy nope\ntheme.pin 12345\ntheme.done 1234567\ntheme.dim ansi:3\ntheme.nothing 000000\n", "", Dark);
    assert_eq!((of(&set, "current"), of(&set, "tab"), of(&set, "busy"), of(&set, "pin"), of(&set, "dim"), of(&set, "text")), ("ff0000", "abcdef", "e0af68", "7dcfff", "565f89", "c0caf5"));
    assert_eq!(w, ["tabrail: theme.busy \"nope\" is not six hex digits: ignored", "tabrail: theme.pin \"12345\" is not six hex digits: ignored", "tabrail: theme.done \"1234567\" is not six hex digits: ignored", "tabrail: theme.dim \"ansi:3\" is not six hex digits: ignored"]);
    assert_eq!(run("theme.text 111111\ntheme.text 222222\n", "", Dark).0.iter().filter(|(k, _)| k == "text").count(), 1, "one entry per key");
}

#[test]
fn tabrail_palette_wins_over_the_override_and_the_theme_and_its_first_pair_of_a_key_wins() {
    let (set, w) = run("theme tokyo-night\ntheme.current ff0000\ntheme.text 111111\n", "current=00ff00, tab=nope,text=#ABCDEF,text=999999,fail=aaaaaa,foo=bbbbbb", Dark);
    assert_eq!((of(&set, "current"), of(&set, "text"), of(&set, "tab"), of(&set, "wait"), of(&set, "foo")), ("00ff00", "abcdef", "a9b1d6", "f7768e", ""));
    assert!(w.is_empty(), "the old reader dropped a bad pair without a word");
    assert_eq!(set.len(), KEYS.len(), "no key of its own");
}

#[test]
fn a_name_with_no_theme_is_the_default_with_one_warning_and_the_rest_still_applies() {
    let (set, w) = run("theme solarized\ntheme.text 123456\n", "", Light);
    assert_eq!((of(&set, "text"), of(&set, "current")), ("123456", "b4befe"));
    assert_eq!(w, ["tabrail: no theme \"solarized\" (theme): catppuccin-mocha is used"]);
    for name in ["Gruvbox", "palette", "../themes/gruvbox", "terminal2"] {
        assert_eq!(run(&format!("theme {name}\n"), "", Dark).1.len(), 1, "{name:?}: a name is one of the five, exactly");
    }
}

#[test]
fn auto_switch_picks_the_light_or_the_dark_row_by_the_background_and_only_when_it_is_on() {
    let rows = "theme gruvbox\nlight-theme tokyo-night\ndark-theme terminal\n";
    let on = format!("{rows}auto-theme on\n");
    assert_eq!((of(&run(&on, "", Light).0, "wait"), of(&run(&on, "", Dark).0, "wait")), ("f7768e", "ansi:1"));
    assert_eq!(of(&run(rows, "", Light).0, "wait"), "fb4934", "Auto off: the Theme row, whatever the background");
    for off in ["auto-theme off\n", "auto-theme yes\n", "auto-theme ON\n", "auto-theme\n"] {
        assert_eq!(of(&run(&format!("{rows}{off}"), "", Light).0, "wait"), "fb4934", "{off:?}");
    }
    let bare = "auto-theme on\n";
    assert_eq!((of(&run(bare, "", Light).0, "wait"), of(&run(bare, "", Dark).0, "wait")), ("d20f39", "f38ba8"), "no light or dark row: latte and mocha");
    let (set, w) = run("auto-theme on\nlight-theme nowhere\n", "", Light);
    assert_eq!((of(&set, "wait"), w), ("d20f39", vec!["tabrail: no theme \"nowhere\" (light-theme): catppuccin-latte is used".to_string()]), "the Light row's own default, which the page shows for it");
    assert_eq!(of(&run("auto-theme on\ndark-theme nowhere\n", "", Dark).0, "wait"), "f38ba8");
}

#[test]
fn the_background_is_asked_only_with_auto_switch_on() {
    let asked = Cell::new(0);
    for (text, n) in [("", 0), ("theme gruvbox\n", 0), ("auto-theme off\n", 0), ("auto-theme on\n", 1)] {
        asked.set(0);
        resolve(&super::file(text), "", &|| { asked.set(asked.get() + 1); Dark });
        assert_eq!(asked.get(), n, "{text:?}");
    }
}

#[test]
fn every_key_of_the_palette_can_be_overridden_by_its_own_line_and_by_that_line_only() {
    let (base, _) = run("theme tokyo-night\n", "", Dark);
    for (i, key) in KEYS.iter().enumerate() {
        let hex = format!("{:02x}{:02x}{:02x}", i + 1, 2 * i + 1, 3 * i + 1); // one that no theme has, a different one for each key
        let (set, warnings) = run(&format!("theme tokyo-night\ntheme.{key} {hex}\n"), "", Dark);
        assert!(warnings.is_empty(), "{key}");
        for other in KEYS {
            assert_eq!(of(&set, other), if other == *key { hex.as_str() } else { of(&base, other) }, "theme.{key} and {other}");
        }
    }
}
