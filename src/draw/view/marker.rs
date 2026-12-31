//! A scroll marker's line (view.rs): ` ▲ N more` or ` ▼ N more` dim, and the needs-you mark (draw/attention.rs) in the column of a header's `+`, one in from the edge,
//! only where the text and the mark both fit; else the line is the text alone, as it was.
use crate::draw::{attention::Mark, fg, fit};

pub(super) fn line(glyph: char, count: usize, width: usize, mark: Option<Mark>) -> String {
    let (text, dim) = (format!(" {glyph} {count} more"), fg("dim"));
    match mark.filter(|_| text.chars().count() + 3 <= width) {
        Some((mark, key)) => format!("{dim}{}{}{mark}{dim} \x1b[0m", fit(&text, width - 2), fg(key)),
        None => format!("{dim}{}\x1b[0m", fit(&text, width)),
    }
}
