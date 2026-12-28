//! A dragged row's ghost (drag.rs). From its first move off the pressed row the dragged tab or group
//! leaves its place in the list and the ghost -- that row in reverse video, after the guides of the
//! group it would join (head.rs lights that group's header) -- sits at the pointer's row, the list
//! opened around it. A tab's spot comes from the row above it alone (tab.rs); a group's also from the
//! pointer's column, which picks among the levels that row offers (group.rs, level.rs). Drawn from the
//! last frame (frame.rs) alone: no tmux command, no process.
use crate::draw::{tree::Lead, Row};
use crate::drag::Drag;
use crate::frame::Frame;

/// Where a dragged tab or group would land.
#[derive(Clone, Debug, PartialEq)]
pub enum Spot {
    After(String), // right after this tab, in its group
    First(String), // first in this unfolded group (its only tab of its own if it has none)
    Last(String),  // last in this folded group
    // a group's: into this group (None top level), before this one (None last in it)
    Tree(Option<String>, Option<String>),
}

/// The list without the dragged row, `d.spot` set from where the pointer stands; None unless a tab or
/// a group is dragged off its row.
pub fn place(f: &Frame, d: &mut Drag) -> Option<(Vec<String>, Vec<Row>)> {
    if over_entry(f, d) {
        return None; // the pointer is on a line of the agents block: no drop target, no ghost (drag.rs lets go there as a no-op)
    }
    match d.what {
        Row::Tab(_) => tab::place(f, d),
        Row::Group(..) => group::place(f, d),
        Row::Nothing | Row::Agent(_) => None, // an entry of the agents block is no drag
    }
}

/// The frame's lines and rows with the ghost at its spot; `d.spot` follows the pointer.
pub fn screen(f: &Frame, d: &mut Drag) -> Option<(Vec<String>, Vec<Row>)> {
    if over_entry(f, d) {
        return None;
    }
    match d.what {
        Row::Tab(_) => tab::screen(f, d),
        Row::Group(..) => group::screen(f, d),
        Row::Nothing | Row::Agent(_) => None,
    }
}

/// Whether the pointer stands on a line of the agents block (draw/block.rs).
fn over_entry(f: &Frame, d: &Drag) -> bool {
    d.at.is_some_and(|y| matches!(f.screen.rows.get(y), Some(Row::Agent(_))))
}

/// Whether the dragged row has no row of its own in `f` at all: its drag ends there, as no ghost can
/// show where it would land (turn.rs). A tab drawn twice keeps both rows in reach, so one row gone is
/// not this.
pub fn gone(f: &Frame, d: &Drag) -> bool {
    let own = |r: &Row| match (&d.what, r) {
        (Row::Tab(src), Row::Tab(id)) => id == src,
        (Row::Group(src, ..), Row::Group(n, ..)) => n == src,
        (Row::Agent(src), Row::Agent(id)) => id == src, // its press: the drag lives while its line is drawn
        _ => false,
    };
    !matches!(d.what, Row::Nothing) && !drawn(f).iter().any(own)
}

/// The rows on screen: draw.rs pads the lines to the pane's height but leaves `rows` as long as the
/// list, so rows past the last line hold no ghost (`lines` counts the clock's, `rows` does not); a list the
/// view cuts (draw/view.rs) has the pane's rows and no more.
fn drawn(f: &Frame) -> &[Row] {
    &f.screen.rows[..f.screen.rows.len().min(f.screen.lines.len())]
}

/// The rows for a dragged group (group.rs, level.rs): `drawn`, with the row of each scroll marker (a `Row::Nothing` whose line is not
/// blank, draw/view.rs) a tab of no id, beside which no group shows: rows lie hidden there, and a blank row would offer the top level.
fn bare(f: &Frame) -> Vec<Row> {
    let blank = |i: usize| i <= f.screen.top || f.screen.lines.get(i.wrapping_sub(1)).is_none_or(String::is_empty); // the pinned lines: headings, none a marker
    drawn(f).iter().enumerate().map(|(i, r)| if matches!(r, Row::Nothing) && !blank(i) { Row::Tab(String::new()) } else { r.clone() }).collect()
}

/// `line`, a row after `lead`, in reverse video after its guides.
fn reverse(line: &str, lead: &Lead) -> String {
    let (guides, rest) = line.split_at(lead.text.len());
    format!("{guides}\x1b[7m{}\x1b[0m", rest.replace("\x1b[0m", "\x1b[0m\x1b[7m"))
}

pub mod group;
pub mod level;
mod tab;
#[cfg(test)]
mod tests;
