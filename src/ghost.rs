//! A dragged tab's ghost (drag.rs). From its first move off the pressed row the tab's row leaves its
//! place and the ghost, that row in reverse video after the guides of the group it would join, sits at
//! the pointer's row, the list opened around it, that group's header lit (head.rs). Where it lands
//! comes from the row above it in the list without the tab: another tab's row puts it right after that
//! tab, in its group; an unfolded group's header first in that group, a folded one's last in it (the
//! group stays folded, its count as it was); a blank row or the top leaves it where it last stood, at
//! first its own place, and there too once a newer frame lost that row. Every row shown at the press
//! stays shown. Drawn from the last frame (frame.rs) alone: no tmux command, no process.
use crate::draw::{tree::Lead, Row};
use crate::drag::{tab, Drag};
use crate::frame::Frame;
use crate::{groups, head, row};

/// Where a dragged tab would land.
#[derive(Clone, Debug, PartialEq)]
pub enum Spot {
    After(String), // right after this tab, in its group
    First(String), // first in this unfolded group (its only tab of its own if it has none)
    Last(String),  // last in this folded group
}

/// The list without the dragged tab's row (lines and rows as draw.rs makes them, the clock left out),
/// `d.spot` set from the row above the pointer's in it; None unless a tab is dragged off its row.
pub fn place(f: &Frame, d: &mut Drag) -> Option<(Vec<String>, Vec<Row>)> {
    let (Row::Tab(src), Some(at)) = (&d.what, d.at) else { return None };
    let s = &f.screen;
    let end = s.lines.len().checked_sub(1)?; // the clock's line
    let (mut lines, mut rows) = (s.lines[..end].to_vec(), drawn(f).to_vec());
    // the row pressed: a hand-written Default line draws Default's tabs twice (groups.rs)
    let grabbed = |r: &Row| matches!(r, Row::Tab(id) if id == src);
    let from = if rows.get(d.row).is_some_and(grabbed) { d.row } else { rows.iter().position(grabbed)? };
    lines.remove(from - 1);
    rows.remove(from);
    let spot = match at.checked_sub(1).and_then(|y| rows.get(y)) {
        Some(Row::Tab(id)) if id != src => Some(Spot::After(id.clone())), // never after itself
        Some(Row::Group(g, ..)) if f.folded.contains(g) => Some(Spot::Last(g.clone())),
        Some(Row::Group(g, ..)) => Some(Spot::First(g.clone())),
        _ => None,
    };
    // one kept from an earlier frame only while its row is still there
    let kept = d.spot.take().filter(|s| rows.iter().any(|r| under(s, r, f)));
    d.spot = spot.or(kept).or_else(|| tab::home(&f.tabs, src));
    Some((lines, rows))
}

/// Whether the dragged tab has no row in `f` at all: its drag ends there, as no ghost can show where
/// it would land (turn.rs). A tab drawn twice keeps both rows in reach, so one row gone is not this.
pub fn gone(f: &Frame, d: &Drag) -> bool {
    let Row::Tab(src) = &d.what else { return false };
    !drawn(f).iter().any(|r| matches!(r, Row::Tab(id) if id == src))
}

/// The rows on screen: draw.rs pads the lines to the pane's height but leaves `rows` as long as the
/// list, so rows past the last line hold no ghost (`lines` counts the clock's, `rows` does not).
fn drawn(f: &Frame) -> &[Row] {
    &f.screen.rows[..f.screen.rows.len().min(f.screen.lines.len())]
}

/// Whether the ghost at `spot` goes right under row `r`: the tab it follows, its group's header.
fn under(spot: &Spot, r: &Row, f: &Frame) -> bool {
    match (spot, r) {
        (Spot::After(id), Row::Tab(t)) => t == id,
        (Spot::First(g), Row::Group(n, ..)) => n == g && !f.folded.contains(g),
        (Spot::Last(g), Row::Group(n, ..)) => n == g && f.folded.contains(g),
        _ => false,
    }
}

/// The frame's lines and rows with the ghost, while a tab is dragged off its row; `d.spot` follows
/// the pointer.
pub fn screen(f: &Frame, d: &mut Drag) -> Option<(Vec<String>, Vec<Row>)> {
    let (mut lines, mut rows) = place(f, d)?;
    let (Row::Tab(src), Some(spot), Some(at)) = (&d.what, &d.spot, d.at) else { return None };
    let group = match spot {
        Spot::After(id) => &f.tabs.iter().find(|t| &t.id == id)?.group,
        Spot::First(g) | Spot::Last(g) => g,
    };
    // under the row above the pointer when the spot is that row's, else (kept, home) its first
    let above = at.checked_sub(1).filter(|&y| rows.get(y).is_some_and(|r| under(spot, r, f)));
    let anchor = above.or_else(|| rows.iter().position(|r| under(spot, r, f)))?;
    let i = groups::find(&f.groups, group)?;
    let lead = &f.screen.tree.iter().find(|s| s.group == i)?.tabs;
    let tab = f.tabs.iter().find(|t| &t.id == src)?;
    let lit = rows[..=anchor].iter().rposition(|r| matches!(r, Row::Group(n, ..) if n == group))?;
    lines[lit - 1] = head::lit(&lines[lit - 1], &f.groups[i].tint);
    lines.insert(anchor, reverse(&row::tab(tab, lead, f.size.0, f.now), lead));
    rows.insert(anchor + 1, Row::Tab(src.clone()));
    lines.push(f.screen.lines.last()?.clone()); // the clock
    Some((lines, rows))
}

/// `line`, a tab's row after `lead`, in reverse video after its guides.
fn reverse(line: &str, lead: &Lead) -> String {
    let (guides, rest) = line.split_at(lead.text.len());
    format!("{guides}\x1b[7m{}\x1b[0m", rest.replace("\x1b[0m", "\x1b[0m\x1b[7m"))
}

#[cfg(test)]
mod tests;
