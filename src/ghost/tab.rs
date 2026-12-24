//! A dragged tab's ghost (ghost.rs). Where it lands comes from the row above it in the list without
//! the tab: another tab's row puts it right after that tab, in its group; an unfolded group's header
//! first in that group, a folded one's last in it (the group stays folded, its count as it was); a
//! blank row or the top leaves it where it last stood, at first its own place, and there too once a
//! newer frame lost that row.
use super::{drawn, reverse, Spot};
use crate::drag::{tab::home, Drag};
use crate::draw::{pin, Row};
use crate::frame::Frame;
use crate::{groups, head, row};

/// The list without the dragged tab's row (lines and rows as draw.rs makes them, the clock left out),
/// `d.spot` set from the row above the pointer's in it.
pub fn place(f: &Frame, d: &mut Drag) -> Option<(Vec<String>, Vec<Row>)> {
    let (Row::Tab(src), Some(at)) = (&d.what, d.at) else { return None };
    let s = &f.screen;
    let end = s.lines.len().checked_sub(1)?; // the clock's line
    let (mut lines, mut rows) = (s.lines[..end].to_vec(), pin::unpin(&f.tabs, drawn(f)));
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
    d.spot = spot.or(kept).or_else(|| home(&f.tabs, src));
    Some((lines, rows))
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
        Spot::Tree(..) => return None, // a group's spot, never a tab's
    };
    // under the row above the pointer when the spot is that row's, else (kept, home) its first
    let above = at.checked_sub(1).filter(|&y| rows.get(y).is_some_and(|r| under(spot, r, f)));
    let anchor = above.or_else(|| rows.iter().position(|r| under(spot, r, f)))?;
    let i = groups::find(&f.groups, group)?;
    let lead = &f.screen.tree.iter().find(|s| s.group == i)?.tabs;
    let tab = f.tabs.iter().find(|t| &t.id == src)?;
    if let Some(lit) = rows[..=anchor].iter().rposition(|r| matches!(r, Row::Group(n, ..) if n == group)) { // none: scrolled off
        lines[lit - 1] = head::lit(&lines[lit - 1], &f.groups[i].tint);
    }
    lines.insert(anchor, reverse(&row::tab(tab, lead, f.size.0, f.now), lead));
    rows.insert(anchor + 1, Row::Tab(src.clone()));
    lines.push(f.screen.lines.last()?.clone()); // the clock
    Some((lines, rows))
}
