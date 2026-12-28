//! The palette's lookup, the one place the colours come from (draw.rs re-exports it): a colour's hex by key, an SGR escape from it.

pub(crate) const DIM: &str = "6c7086";

/// A colour's hex: Catppuccin Mocha, or `TABRAIL_PALETTE`'s (`key=hex` pairs, comma separated; the keys
/// text, current, tab, busy, pin, wait, done, dim and dark, the text on a lit header, and failed, only the failed mark's: `fail` is `wait`). Read once.
pub(crate) fn hex(key: &str) -> String {
    static SET: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    pick(SET.get_or_init(|| parse(&std::env::var("TABRAIL_PALETTE").unwrap_or_default())), key)
}

/// The colour of `key` in `set`, else Mocha's.
pub(crate) fn pick(set: &[(String, String)], key: &str) -> String {
    let key = match key { "text" | "current" | "tab" | "busy" | "pin" | "wait" | "done" | "dark" | "failed" => key, "fail" => "wait", _ => "dim" };
    if let Some((_, v)) = set.iter().find(|(k, _)| k == key) { return v.clone(); }
    match key {
        "text" => "cdd6f4", "current" => "b4befe", "tab" => "a6adc8", "busy" => "f9e2af", "pin" => "94e2d5",
        "wait" => "f38ba8", "done" => "a6e3a1", "dark" => "1e1e2e", "failed" => "fab387", _ => DIM,
    }.into()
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

pub(crate) fn rgb(layer: u8, hex: &str) -> String {
    let c = |i: usize| u8::from_str_radix(hex.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0);
    format!("\x1b[{layer};2;{};{};{}m", c(0), c(2), c(4))
}
