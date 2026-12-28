//! The palette's lookup, the one place the colours come from (draw.rs re-exports it): a colour's value by key, an SGR escape from it. The set is theme.rs's `resolve`d:
//! a theme's colours, the settings file's `theme.KEY` lines and `TABRAIL_PALETTE` over it. A process sets it once at its start (`set`, main.rs); one that did not (a unit
//! test) resolves the very same way from the environment and the default theme at its first lookup, so the tests run the production path.
use crate::theme::{self, KEYS};
use std::sync::OnceLock;

#[cfg(test)]
pub(crate) const DIM: &str = "6c7086";

static SET: OnceLock<Vec<(String, String)>> = OnceLock::new();

/// The process's colours, once: a later call, or one after the first lookup, changes nothing.
pub(crate) fn set(table: Vec<(String, String)>) {
    let _ = SET.set(table);
}

/// A colour's value: six hex digits, or `ansi:N` (the terminal's own palette entry, the `terminal` theme's). The keys are theme.rs's `KEYS` (`failed` is only the failed
/// chat's mark: `fail` is `wait`). Read once.
pub(crate) fn hex(key: &str) -> String {
    pick(SET.get_or_init(|| theme::resolve(&|_| None, &std::env::var("TABRAIL_PALETTE").unwrap_or_default(), &|| theme::Bg::Dark).0), key)
}

/// The colour of `key` in `set`, else the default theme's.
pub(crate) fn pick(set: &[(String, String)], key: &str) -> String {
    let key = if KEYS.contains(&key) { key } else if key == "fail" { "wait" } else { "dim" };
    set.iter().find(|(k, _)| k == key).map_or_else(|| theme::mocha(key), |(_, v)| v.clone())
}

/// The pairs of a palette setting; one that is not six hex digits is dropped.
pub(crate) fn parse(set: &str) -> Vec<(String, String)> {
    set.split(',').filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().trim_start_matches('#').to_lowercase()))
        .filter(|(_, v)| v.len() == 6 && v.chars().all(|c| c.is_ascii_hexdigit())).collect()
}

pub(crate) fn fg(key: &str) -> String {
    rgb(38, &hex(key))
}

/// An SGR escape for `colour` on `layer` (38 the text, 48 the background): `ansi:N` the terminal's palette entry N (`38;5;N`, no hex), else six hex digits.
pub(crate) fn rgb(layer: u8, colour: &str) -> String {
    if let Some(n) = colour.strip_prefix("ansi:") {
        return format!("\x1b[{layer};5;{}m", n.parse::<u8>().unwrap_or(7));
    }
    let c = |i: usize| u8::from_str_radix(colour.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    format!("\x1b[{layer};2;{};{};{}m", c(0), c(2), c(4))
}
