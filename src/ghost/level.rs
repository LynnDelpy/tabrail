//! Which levels a row offers a dragged group, and which of them the pointer's column picks
//! (ghost/group.rs). The ghost row sits between the row above it and the row below it, both in the
//! list without the dragged tree: deepest one deeper than the group whose header or last own tab is
//! above (a group there shows after that group's own tabs), shallowest the level of the row below (a
//! shallower ghost would take that row from its parent), top level where no row follows. Never into
//! Default, which stays last and holds no subgroups.
use super::group::{names, within};
use crate::draw::Row;
use crate::frame::Frame;
use crate::ghost::Spot;
use crate::groups;

/// The row above the ghost's and the first row below it that is not blank: a top-level tree's blank
/// line stands between its last row and the next header.
fn around<'a>(rows: &'a [Row], at: usize) -> (Option<&'a Row>, Option<&'a Row>) {
    (at.checked_sub(1).and_then(|y| rows.get(y)),
     rows.get(at.min(rows.len())..).and_then(|r| r.iter().find(|r| !matches!(r, Row::Nothing))))
}

/// The shallowest and deepest level row `at` of `rows` offers; None where no group would show there:
/// among another group's own tabs, in or after Default, or past the end of the list.
pub fn levels(f: &Frame, rows: &[Row], at: usize) -> Option<(usize, usize)> {
    let (above, below) = around(rows, at);
    let depth = |name: &str| groups::find(&f.groups, name).map(|i| f.groups[i].depth);
    let shallow = match below {
        Some(Row::Group(n, ..)) => depth(n)?,
        Some(Row::Tab(_)) => return None, // between a group's own tabs: no group shows there
        _ => 0,
    };
    let deep = match above {
        Some(Row::Nothing) => return Some((0, 0)), // the top or a blank row: top level only
        Some(Row::Group(n, ..)) if n != "Default" => depth(n)? + 1,
        Some(Row::Tab(id)) => depth(group_of(f, id).filter(|g| *g != "Default")?)? + 1,
        _ => return None, // Default's header, or no row above at all
    };
    (shallow <= deep).then_some((shallow, deep))
}

/// The spot the pointer picks at row `at`, its column `x` (1-based): the deepest level the row offers
/// whose fold arrow (column 2 × level, counted from 0) is at or left of the pointer, else the
/// shallowest one.
pub fn spot(f: &Frame, rows: &[Row], (at, x): (usize, usize)) -> Option<Spot> {
    let (shallow, deep) = levels(f, rows, at)?;
    let level = (x.saturating_sub(1) / 2).clamp(shallow, deep);
    let (above, below) = around(rows, at);
    let depth = |name: &str| groups::find(&f.groups, name).map(|i| f.groups[i].depth);
    // before the row below while that is as deep as the ghost, else last in its parent; Default is no
    // group of the file: before it means last at top level
    let before = match below {
        Some(Row::Group(n, ..)) if n != "Default" && depth(n) == Some(level) => Some(n.clone()),
        _ => None,
    };
    let parent = match level.checked_sub(1) {
        None => None,
        Some(d) => {
            let host = match above {
                Some(Row::Group(n, ..)) => n.clone(),
                Some(Row::Tab(id)) => group_of(f, id)?.clone(),
                _ => return None,
            };
            let i = groups::ancestor(&f.groups, groups::find(&f.groups, &host)?, d)?;
            Some(f.groups[i].name.clone())
        }
    };
    Some(Spot::Tree(parent, before))
}

/// The row a ghost at `spot` stands on: the row of the group it goes before, else the first row after
/// its parent's tree, else Default's header (last at top level goes before Default); None once the
/// spot's groups have left the frame.
pub fn row_of(f: &Frame, rows: &[Row], spot: &Spot) -> Option<usize> {
    let Spot::Tree(parent, before) = spot else { return None };
    let head = |name: &str| rows.iter().position(|r| matches!(r, Row::Group(n, ..) if n == name));
    let Some(p) = parent else {
        return Some(before.as_deref().and_then(head).or_else(|| head("Default")).unwrap_or(rows.len()));
    };
    if let Some(y) = before.as_deref().and_then(head) {
        return Some(y);
    }
    let (i, names) = (head(p)?, names(f, p)?); // last in its parent: right after that parent's tree
    Some(i + 1 + rows[i + 1..].iter().take_while(|r| within(f, &names, r)).count())
}

/// The group of the tab row `id`.
fn group_of<'a>(f: &'a Frame, id: &str) -> Option<&'a String> {
    f.tabs.iter().find(|t| t.id == id).map(|t| &t.group)
}

/// Whether the ghost at row `at` is the last shown subgroup of the group `p` it joins: no row of
/// `p`'s tree follows it, so its connector is └ (tree.rs), ├ with one.
pub fn last_in(f: &Frame, rows: &[Row], p: &str, at: usize) -> bool {
    let names = names(f, p).unwrap_or_default();
    !rows[at.min(rows.len())..].iter().any(|r| within(f, &names, r))
}
