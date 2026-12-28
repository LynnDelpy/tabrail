//! The sidebar as a window onto its list (draw.rs). The header line, the dashboard's row (pin.rs) and the agents block (block.rs: `cut_at`'s `top` counts them) stay on top, the clock at
//! the bottom, and the groups and tabs between them scroll: `@sidebar_scroll`, one tmux option every tab's sidebar reads, is
//! how many lines of the list lie above the window. A dim `▲ N more` stands on the window's first line and a `▼ N more` on its
//! last where rows are out of view; N counts the tab and group rows there, the row a marker stands on too and never a blank
//! line between trees. A marker's row is `Row::Nothing`: menus, clicks and drags read the screen as drawn and know no offset.
//! The list ends at its last row (the blank after the last tree scrolls with nothing), and a list whose rows all fit is
//! cut as it always was, with no marker. A window of three lines or fewer has no marker, and still shows the offset.
//! `Scroll::follow` moves the offset where the current tab is out of view, by the least that shows it (and its group's header
//! where both fit): frame.rs writes it, for a sidebar just shown only; the other writer is the wheel (wheel.rs, turn/wheel.rs).
use super::{fg, fit, Row};
use crate::model::Tab;
use std::ops::Range;

mod wheel;
pub use wheel::View;

/// The offset read from tmux, and whether this frame may move it to the current tab.
#[derive(Clone, Copy, Default)]
pub struct Scroll {
    pub at: usize,
    pub follow: bool,
}

/// `@sidebar_scroll`'s text as an offset: nothing, junk and a negative number read as 0, a number too big for one the end.
pub fn read(text: &str) -> usize {
    let text = text.trim();
    text.parse().unwrap_or(if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) { usize::MAX } else { 0 })
}

/// The lines of a list of `n` that a window `w` high shows from offset `s` as rows: a marker takes the first line below the
/// top and the last above the end, so the view and the follow cannot disagree about what is on screen.
fn visible(s: usize, n: usize, w: usize) -> Range<usize> {
    let marks = w > 3;
    (s + (marks && s > 0) as usize)..(s + w - (marks && s + w < n) as usize)
}

/// The lines before the clock, the rows that go with them and the view they are: where it stands, how far it goes and where
/// the follow moved it, if it did.
#[cfg(test)]
pub fn cut(lines: Vec<String>, rows: Vec<Row>, tabs: &[Tab], dims: (usize, usize), scroll: Scroll) -> (Vec<String>, Vec<Row>, View) {
    cut_at(lines, rows, tabs, super::pin::lines(tabs), dims, scroll)
}

/// `cut` with `top` lines pinned: the header and the dashboard's row, and with an agents block (block.rs) its lines too, which the screen counts as drawn.
pub fn cut_at(mut lines: Vec<String>, mut rows: Vec<Row>, tabs: &[Tab], top: usize, (room, width): (usize, usize), scroll: Scroll)
              -> (Vec<String>, Vec<Row>, View) {
    let w = room.saturating_sub(top);
    // rows[0] is none of the lines': row r is lines[r - 1]. The list ends at its last row
    let n = rows.iter().rposition(|r| !matches!(r, Row::Nothing)).unwrap_or(0).saturating_sub(top);
    if top + n <= room || w == 0 {
        lines.resize(room, String::new());
        return (lines, rows, View::default());
    }
    let list = rows.split_off(top + 1);
    let mut at = scroll.at.min(n - w);
    let current = tabs.iter().find(|t| t.current).map(|t| t.id.as_str());
    let moved = scroll.follow.then(|| follow(&list[..n], at, w, current)).flatten();
    at = moved.unwrap_or(at);
    let more = |glyph: char, range: Range<usize>| {
        let count = list[range].iter().filter(|r| !matches!(r, Row::Nothing)).count();
        format!("{}{}\x1b[0m", fg("dim"), fit(&format!(" {glyph} {count} more"), width))
    };
    let mut shown: Vec<String> = lines.split_off(top).drain(at..at + w).collect();
    let mut seen = list[at..at + w].to_vec();
    let rows_in = visible(at, n, w); // the marker stands where the rows stop
    if rows_in.start > at {
        (shown[0], seen[0]) = (more('▲', 0..at + 1), Row::Nothing);
    }
    if rows_in.end < at + w {
        (shown[w - 1], seen[w - 1]) = (more('▼', at + w - 1..n), Row::Nothing);
    }
    lines.extend(shown);
    rows.extend(seen);
    (lines, rows, View { at, max: n - w, moved })
}

/// The offset that puts the current tab on screen with the least movement from `at`, and its group's header too where both fit;
/// None where it is on screen already (a tab drawn twice counts once any copy shows), or is no row of the list: the pinned
/// dashboard, a tab in a folded group.
fn follow(list: &[Row], at: usize, w: usize, current: Option<&str>) -> Option<usize> {
    let own = |r: &Row| matches!((r, current), (Row::Tab(id), Some(c)) if id == c);
    let tab = list.iter().position(own)?;
    let shows = |s: usize, i: usize| visible(s, list.len(), w).contains(&i);
    if list.iter().enumerate().any(|(i, r)| own(r) && shows(at, i)) {
        return None;
    }
    let head = list[..tab].iter().rposition(|r| matches!(r, Row::Group(..)));
    let best = |both: bool| {
        (0..=list.len() - w).filter(|&s| shows(s, tab) && (!both || head.map_or(true, |h| shows(s, h))))
                            .min_by_key(|&s| s.abs_diff(at))
    };
    best(true).or_else(|| best(false))
}

#[cfg(test)]
mod tests;
