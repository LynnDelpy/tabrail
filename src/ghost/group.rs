//! A dragged group's ghost (ghost.rs): its whole tree leaves the list and the ghost, its header
//! folded to one row in reverse video, sits at the pointer's row with the guides of the group it
//! would join, that group's header lit (none at top level). The pointer's column picks among the
//! levels that row offers (level.rs); a row offering none leaves the ghost where it last stood, at
//! first its own place. Default never moves, so a drag of it shows nothing.
use super::{drawn, level, reverse, Spot};
use crate::drag::group::home;
use crate::drag::Drag;
use crate::draw::{pin, tree::{colour, Lead}, Row};
use crate::frame::Frame;
use crate::{groups, head, menu::clean};

/// The list without the dragged group's tree (lines and rows as draw.rs makes them, the clock left
/// out), `d.spot` set from the pointer's row and column in it.
pub fn place(f: &Frame, d: &mut Drag) -> Option<(Vec<String>, Vec<Row>)> {
    let (Row::Group(src, ..), Some(at)) = (&d.what, d.at) else { return None };
    let at = at.max(pin::below(&f.tabs)); // never above the pinned row
    // Default never moves, and a name tmux's command strings cannot carry has no drop to promise
    let i = groups::find(&f.groups, src).filter(|_| src != "Default" && clean(src) == *src && !src.contains('`'))?;
    let end = f.screen.lines.len().checked_sub(1)?; // the clock's line
    let (mut lines, mut rows) = (f.screen.lines[..end].to_vec(), pin::unpin(&f.tabs, drawn(f)));
    let names = names(f, src)?;
    let from = rows.iter().position(|r| matches!(r, Row::Group(n, ..) if n == src))?;
    let mut n = 1 + rows[from + 1..].iter().take_while(|r| within(f, &names, r)).count();
    if f.groups[i].depth == 0 && matches!(rows.get(from + n), Some(Row::Nothing)) && lines.get(from + n - 1).is_some_and(String::is_empty) {
        n += 1; // the blank line after a top-level tree goes with it, not a scroll marker's (draw/view.rs)
    }
    lines.drain(from.checked_sub(1)?..from - 1 + n);
    rows.drain(from..from + n);
    let spot = level::spot(f, &rows, (at, d.x));
    // its own place as the list draws it: let go there, the release writes nothing, also where a
    // sibling the file holds but no sidebar draws puts the file's own place (home) elsewhere
    let own = level::spot(f, &rows, (from, 2 * f.groups[i].depth + 1));
    let spot = if spot.is_some() && spot == own { home(&f.groups, src) } else { spot };
    // one kept from an earlier frame only while its groups are still drawn
    let kept = d.spot.take().filter(|s| level::row_of(f, &rows, s).is_some());
    d.spot = spot.or(kept).or_else(|| home(&f.groups, src));
    Some((lines, rows))
}

/// The frame's lines and rows with the ghost, while a group is dragged off its row; `d.spot` follows
/// the pointer.
pub fn screen(f: &Frame, d: &mut Drag) -> Option<(Vec<String>, Vec<Row>)> {
    let (mut lines, mut rows) = place(f, d)?;
    let (Row::Group(src, ..), Some(at)) = (&d.what, d.at) else { return None };
    let at = at.max(pin::below(&f.tabs));
    let Some(spot @ Spot::Tree(parent, _)) = &d.spot else { return None };
    // at the pointer's row while that row offers a level, else where the spot kept from before stands
    let row = if level::levels(f, &rows, at).is_some() { at } else { level::row_of(f, &rows, spot)? };
    let anchor = row.checked_sub(1).filter(|&a| a <= lines.len())?;
    let i = groups::find(&f.groups, src)?;
    let (level, lead) = lead(f, &rows, parent.as_deref(), row)?;
    let names = names(f, src)?;
    let n = f.tabs.iter().filter(|t| names.contains(&t.group)).count(); // its tree's tabs, as folded
    let time = f.timers.label(src, f.now);
    let timed = time.is_some(); // without one head.rs draws a ▷, which a ghost has no click for
    let line = head::row(&f.groups[i], &lead, true, n, time, f.size.0).0;
    if let Some(p) = parent.as_deref().filter(|_| level > 0) {
        let head = |r: &Row| matches!(r, Row::Group(n, ..) if n == p);
        let lit = rows[..=anchor.min(rows.len().saturating_sub(1))].iter().rposition(head)?;
        lines[lit - 1] = head::lit(&lines[lit - 1], &f.groups[groups::find(&f.groups, p)?].tint);
    }
    lines.insert(anchor, reverse(&head::ghost(&line, src, timed), &lead));
    rows.insert(anchor + 1, Row::Group(src.clone(), None, None));
    lines.resize(f.size.1.saturating_sub(1), String::new()); // its tree's rows gone: pad back for the clock
    lines.push(f.screen.lines.last()?.clone()); // the clock
    Some((lines, rows))
}

/// The ghost's level and the guides before its row: the guides of the group `parent` draws before its
/// own tab rows (tree.rs), with the ghost's connector in that group's column, in its colour. Top
/// level: none, as a top-level group has none.
fn lead(f: &Frame, rows: &[Row], parent: Option<&str>, at: usize) -> Option<(usize, Lead)> {
    let Some(p) = parent else { return Some((0, Lead::default())) };
    let i = groups::find(&f.groups, p)?;
    let (level, own) = (f.groups[i].depth + 1, &f.screen.tree.iter().find(|s| s.group == i)?.tabs);
    let c = if level::last_in(f, rows, p, at) { '└' } else { '├' };
    let (text, col) = (&own.text, 2 * level - 2); // the parent's own column: its arrow stands there
    let text = match own.cols == col + 1 {
        true => format!("{}{c}", &text[..text.len() - '│'.len_utf8()]), // its │ there: the connector
        false => format!("{text}{}{}{c}", " ".repeat(col.saturating_sub(own.cols)), colour(&f.groups[i].tint, 38)),
    };
    Some((level, Lead { text, cols: col + 1, pad: 1 }))
}

/// Group `name`'s own name and its descendants': the lines a drag moves, the rows it takes with it.
pub fn names(f: &Frame, name: &str) -> Option<Vec<String>> {
    let i = groups::find(&f.groups, name)?;
    Some(f.groups[i..groups::subtree(&f.groups, i).end].iter().map(|g| g.name.clone()).collect())
}

/// Whether row `r` belongs to one of `names`: its header or one of its own tabs.
pub fn within(f: &Frame, names: &[String], r: &Row) -> bool {
    match r {
        Row::Group(n, ..) => names.contains(n),
        Row::Tab(id) => f.tabs.iter().any(|t| &t.id == id && names.contains(&t.group)),
        Row::Nothing => false,
    }
}
