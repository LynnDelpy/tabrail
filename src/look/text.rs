//! What a chat's line in the agents block says after its name (draw/block.rs): `status::status`'s text with its leading glyph and the blank after it cut off, as
//! the line's mark replaces it (`● waits` is `waits`, `✓ 2m` is `2m`, `⚙ shell 1m` is `shell 1m`, a working chat's `✎ 3m` is `3m`), the one place that does it. A waiting
//! chat adds how long it has waited: the hook writes `@claude_at` whenever it enters a state (field 24; `@claude_since`, field 8, is the turn's start, which is not
//! when it began to wait); none where that is empty, junk or in the future. A chat with an empty `@claude` says nothing: what its row says then is the shell's
//! own `⏱`, `✗` or `✓` (status.rs `own`), not the chat's. The tab rows and the agents panel keep their text as it was.
use crate::{model::{ago, Tab, FIELDS}, status};

const AT: usize = 24; // @claude_at
const _: () = assert!(matches!(FIELDS[AT].as_bytes(), b"@claude_at"));

/// The text and the colour kind (status.rs's: busy, wait, done, fail, dim) of `tab`'s line at `now`.
pub fn text(tab: &Tab, now: i64) -> (String, &'static str) {
    if tab.field(super::class::CLAUDE).is_empty() {
        return (String::new(), "dim");
    }
    let (full, kind) = status::status(tab, now);
    let text = bare(&full);
    match tab.field(AT).parse::<i64>().ok().filter(|&at| at > 0 && at <= now) {
        Some(at) if kind == "wait" => (format!("{text} {}", ago(now - at)), kind), // only a chat that waits has the kind: `waits`, and since when
        _ => (text.chars().filter(|c| !c.is_control()).collect(), kind), // `@claude_took` is text of a tmux option: nothing in it steers the terminal
    }
}

/// `text` without its first word where that is one character that is no letter or digit: the glyph of every state status.rs writes.
fn bare(text: &str) -> &str {
    let glyph = |w: &str| matches!((w.chars().next(), w.chars().nth(1)), (Some(c), None) if !c.is_alphanumeric());
    match text.split_once(' ') {
        Some((g, rest)) if glyph(g) => rest,
        None if glyph(text) => "",
        _ => text,
    }
}

#[cfg(test)]
mod tests;
