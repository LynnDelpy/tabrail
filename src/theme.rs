//! Themes: a named set of the palette's keys, one file each in `themes/` (`KEY VALUE` a line, `#` starts a comment, a value six hex digits or `ansi:N`, N 0 to 15: the terminal's
//! own palette entry), compiled into the binary (`include_str!`: the scripts read the very same files, no copy of the table) and resolved once, when a process starts (start.rs).
//! Over the chosen theme come the settings file's `theme.KEY HEX` lines, then `TABRAIL_PALETTE`'s pairs (draw/colour.rs): the sidebar, the panels and the corner all look up through it.
mod auto;
mod start;
pub use auto::Bg;
pub use start::{init, print};
use crate::draw::parse;

/// Every key the code asks for (`fail` is `wait`, anything else `dim`): each theme names all of them.
pub const KEYS: [&str; 10] = ["text", "current", "tab", "busy", "pin", "wait", "done", "dim", "dark", "failed"];
pub const DEFAULT: &str = "catppuccin-mocha"; // today's colours, and what a name with no theme falls back to
const LIGHT: &str = "catppuccin-latte"; // what Auto switch picks on a light background, with no `light-theme` line

pub const THEMES: [(&str, &str); 5] = [
    (DEFAULT, include_str!("../themes/catppuccin-mocha")),
    (LIGHT, include_str!("../themes/catppuccin-latte")),
    ("tokyo-night", include_str!("../themes/tokyo-night")),
    ("gruvbox", include_str!("../themes/gruvbox")),
    ("terminal", include_str!("../themes/terminal")),
];

fn text(name: &str) -> Option<&'static str> {
    THEMES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}

/// Six hex digits (a leading `#` and capitals allowed), lower case, or none.
fn hex6(v: &str) -> Option<String> {
    let v = v.trim().trim_start_matches('#').to_lowercase();
    (v.len() == 6 && v.chars().all(|c| c.is_ascii_hexdigit())).then_some(v)
}

/// A theme file's value: six hex digits or `ansi:N` with N 0 to 15.
fn value(v: &str) -> Option<String> {
    hex6(v).or_else(|| v.strip_prefix("ansi:")?.parse::<u8>().ok().filter(|n| *n < 16).map(|n| format!("ansi:{n}")))
}

/// The pairs of a theme file; a line with no value of its kind is dropped.
pub fn table(text: &str) -> Vec<(String, String)> {
    text.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(|l| {
        let (k, v) = l.trim().split_once(char::is_whitespace)?;
        Some((k.to_string(), value(v.trim())?))
    }).collect()
}

/// The default theme's value of `key`.
pub fn mocha(key: &str) -> String {
    table(text(DEFAULT).unwrap_or_default()).into_iter().find(|(k, _)| k == key).map(|(_, v)| v).unwrap_or_default()
}

fn put(set: &mut Vec<(String, String)>, key: &str, value: String) {
    match set.iter_mut().find(|(k, _)| k == key) {
        Some(pair) => pair.1 = value,
        None => set.push((key.to_string(), value)),
    }
}

/// The colours and the warnings for what the settings file says (`get`: a key's value), `TABRAIL_PALETTE`'s text and, only with Auto switch on, `detect`'s background. Order: the
/// default theme, the chosen one over it, the settings file's `theme.KEY` lines, `TABRAIL_PALETTE`; a name that is no theme (the row's default is used) or a hex that is none is ignored with a warning, the rest applies.
pub fn resolve(get: &dyn Fn(&str) -> Option<String>, palette: &str, detect: &dyn Fn() -> Bg) -> (Vec<(String, String)>, Vec<String>) {
    let mut warnings = Vec::new();
    let (row, fallback) = if get("auto-theme").as_deref() == Some("on") {
        match detect() { Bg::Light => ("light-theme", LIGHT), Bg::Dark => ("dark-theme", DEFAULT) }
    } else {
        ("theme", DEFAULT)
    };
    let name = get(row).filter(|n| !n.is_empty()).unwrap_or_else(|| fallback.to_string());
    let chosen = text(&name).unwrap_or_else(|| {
        warnings.push(format!("tabrail: no theme {name:?} ({row}): {fallback} is used")); // the row's own default, which the page shows for it
        text(fallback).unwrap_or_default()
    });
    let mut set = table(text(DEFAULT).unwrap_or_default());
    table(chosen).into_iter().for_each(|(k, v)| put(&mut set, &k, v));
    for key in KEYS {
        match get(&format!("theme.{key}")).map(|v| (hex6(&v), v)) {
            Some((Some(hex), _)) => put(&mut set, key, hex),
            Some((None, v)) => warnings.push(format!("tabrail: theme.{key} {v:?} is not six hex digits: ignored")),
            None => {}
        }
    }
    parse(palette).into_iter().rev().filter(|(k, _)| KEYS.contains(&k.as_str())).for_each(|(k, v)| put(&mut set, &k, v)); // the first pair of a key wins, as it always did
    (set, warnings)
}

#[cfg(test)]
mod tests;
