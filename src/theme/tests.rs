//! theme.rs: the files, the order the colours come in, Auto's background and the keys the code asks for. `resolve` takes the settings as a closure and never reads the environment
//! or the disk; the one test that reads the sources reads the compiled-in folder of this crate.
use super::*;

mod auto;
mod files;
mod keys;
mod resolve;

/// A settings file's text as `resolve`'s `get`: the last line of a key, the rest of it trimmed.
fn file(text: &str) -> impl Fn(&str) -> Option<String> + '_ {
    move |key| text.lines().rev().map(str::trim).filter_map(|l| l.split_once(char::is_whitespace).or(Some((l, "")))).find(|(k, _)| *k == key).map(|(_, v)| v.trim().to_string())
}

/// What a sidebar would get for that settings text, `TABRAIL_PALETTE`'s text and a terminal of background `bg`.
fn run(text: &str, palette: &str, bg: Bg) -> (Vec<(String, String)>, Vec<String>) {
    resolve(&file(text), palette, &|| bg)
}

fn of<'a>(set: &'a [(String, String)], key: &str) -> &'a str {
    set.iter().find(|(k, _)| k == key).map_or("", |(_, v)| v.as_str())
}
