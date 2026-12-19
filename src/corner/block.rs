//! The Small block: the three most important open items and a count of the rest, the text cut before
//! the tag, dim but for the level marker (`!` high, `↓` low) and the tag, as many columns as the rows
//! need. Colours: Catppuccin Mocha, as the sidebar's (draw.rs). A column is a character.
use super::state::Item;

/// Dim, the tag's colour and a high item's, as the sidebar's palette has them (draw.rs).
pub fn tones() -> (String, String, String) {
    (crate::draw::fg("dim"), crate::draw::fg("current"), crate::draw::fg("wait"))
}
pub const OFF: &str = "\x1b[m";
pub const MIN: i64 = 14; // the columns a corner needs, and takes small and grown
pub const MAX: i64 = 40;
pub const MAXBIG: i64 = 60;

/// The most columns a corner may take in a window `win` wide beside a sidebar of `side` columns (26 if
/// that is not a number): small a third of the window and never over MAX, grown MAXBIG. Never over the
/// room beside the sidebar either.
pub fn cap(win: i64, side: &str, big: bool) -> i64 {
    let w = side.parse::<i64>().unwrap_or(26);
    let c = if big { MAXBIG } else { (win / 3).min(MAX) };
    c.min(win - w - 2)
}

pub fn len(s: &str) -> usize {
    s.chars().count()
}

pub fn pad(n: i64) -> String {
    " ".repeat(n.max(0) as usize)
}

pub fn head(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// The columns the rows take and the rows, at most `w` columns wide; none while nothing is open.
pub fn small(items: &[Item], w: usize) -> Option<(usize, Vec<String>)> {
    let shown = &items[..items.len().min(3)];
    let more = items.len().saturating_sub(3);
    let mut want = shown.iter().map(|i| 4 + len(i.text()) + len(&i.tag)).max()?;
    let tail = format!("+{more} more");
    if more > 0 && 2 + len(&tail) > want {
        want = 2 + len(&tail);
    }
    want = want.min(w);
    let (dim, tagc, high) = tones();
    let mut rows: Vec<String> = shown.iter().map(|it| {
        let mark = match it.level.as_str() { "high" => format!("{high}!"), "low" => format!("{dim}↓"), _ => " ".into() };
        let tag = head(&it.tag, want.saturating_sub(2));
        let room = want as i64 - 4 - len(&tag) as i64;
        let txt = if room < 1 { String::new() } else if len(it.text()) as i64 > room {
            format!("{}…", head(it.text(), room as usize - 1))
        } else { it.text().to_string() };
        let fill = pad(want as i64 - 2 - len(&txt) as i64 - len(&tag) as i64);
        format!("{mark} {dim}{txt}{fill}{tagc}{tag}{OFF}")
    }).collect();
    if more > 0 {
        rows.push(format!("{dim}  {tail}{OFF}"));
    }
    Some((want, rows))
}

#[cfg(test)]
mod tests;
