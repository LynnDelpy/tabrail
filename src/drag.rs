//! The left button, acting on the release. Pressing and letting go on the same tab goes there, on the
//! same group's row folds or unfolds it, both on its time or the ▷ a row without one has (the columns
//! draw reports) stops or starts its timer (tabrail-timer toggle), both on its + opens the name field
//! for a new subgroup of it (tabrail-name sub: this sidebar's control client has no screen for the
//! popup, so tabrail-name finds the terminal showing its tab by its pane). A tab or a group moved off
//! its row shows its ghost where it would land (ghost.rs) and goes there when let go (tab.rs, a
//! group's tree in the groups file: group.rs); let go at its own place, nothing. Nothing switches
//! before the release: the release must reach this same sidebar, which only the current tab shows.
use crate::draw::Row;
use crate::ghost::Spot;
use crate::groups::Group;
use crate::input::Click;
use crate::menu::{clean, Place};
use crate::model::Tab;
use std::collections::HashSet;

pub(crate) const REFRESH: &str = "set-buffer -b sidebar-refresh x"; // the other sidebars redraw on it

/// A left press until its release: the row, column and tab or group pressed; the pointer's row once
/// it was off that row (a tab's ghost shows from then on) and where the ghost stands (ghost.rs). It
/// ends early, with nothing on its release, when it leaves the sidebar or its tab is hidden (turn.rs).
pub struct Drag {
    pub row: usize,
    pub col: usize,
    pub what: Row,
    pub at: Option<usize>,
    pub x: usize, // the pointer's column, the press's until it moves: a dragged group's level
    pub spot: Option<Spot>,
}

impl Drag {
    /// The pointer is on `row`, column `col`: from its first move off the pressed row the ghost
    /// follows it, and the column picks a dragged group's level (ghost/level.rs).
    pub fn to(&mut self, row: usize, col: usize) {
        self.x = col;
        if self.at.is_some() || row != self.row {
            self.at = Some(row);
        }
    }
}

/// tmux commands for a left press or release (a move is Drag::to); `drag` holds the press until the
/// release.
pub fn left(click: &Click, row: Option<&Row>, tabs: &[Tab], groups: &[Group], folded: &HashSet<String>, p: &Place,
            drag: &mut Option<Drag>) -> Vec<String> {
    if click.motion {
        return vec![]; // Drag::to follows it
    }
    if !click.release {
        *drag = match row {
            Some(r @ (Row::Tab(_) | Row::Group(..) | Row::Agent(_))) =>
                Some(Drag { row: click.row, col: click.col, what: r.clone(), at: None, x: click.col, spot: None }),
            _ => None,
        };
        return vec![];
    }
    let on = |col: usize, time: Option<(usize, usize)>| time.is_some_and(|(a, b)| (a..=b).contains(&col));
    let same = |name: &str| matches!(row, Some(Row::Group(g, ..)) if g == name); // the pressed group's row
    // every field named, so that one added later is not swallowed here: x is the ghost's, not a click's
    let Some(Drag { row: from, col, what, at, x: _, spot }) = drag.take() else { return vec![] };
    if matches!(row, Some(Row::Agent(_))) && !matches!(what, Row::Agent(_)) {
        return vec![]; // let go over the agents block: no drop target
    }
    match what {
        Row::Agent(src) if at.is_none() || matches!(row, Some(Row::Agent(id)) if *id == src) => agent::go(&src, tabs), // a click on its line or its note's
        Row::Agent(_) => vec![], // moved off it: an entry is no drag
        Row::Tab(src) if at.is_some() => tab::drop(&src, spot.as_ref(), tabs),
        Row::Tab(src) => vec![format!("select-window -t {src}")],
        // moved off its row: where the ghost stood, its own place and Default sending nothing
        Row::Group(src, ..) if at.is_some() => group::drop(&src, spot.as_ref(), groups, p.grouper),
        // both on the time or ▷ as it was at the press; a name clean() changes folds, as its menu has no
        // timer items (the cleaned name would key another group's timer); tabrail-timer redraws all
        Row::Group(src, time, _) if from == click.row && on(col, time) && on(click.col, time) && clean(&src) == src =>
            vec![format!("run-shell -b \"{} toggle '{src}'\"", p.timer)],
        // both on the + as it was at the press, on that group's row (no + on Default or a name clean()
        // changes); no CLIENT: tabrail-name finds the terminal by the pane, %12 written p12
        Row::Group(src, _, Some(plus)) if from == click.row && col == plus && click.col == plus && same(&src) =>
            vec![format!("run-shell -b \"{} sub '{src}' '' '' {}\"", p.namer, p.pane.replace('%', "p"))],
        Row::Group(src, ..) => fold(&src, folded), // no ghost: the press never left its row
        Row::Nothing => vec![],
    }
}

fn fold(name: &str, folded: &HashSet<String>) -> Vec<String> {
    let mut f = folded.clone();
    if !f.remove(name) {
        f.insert(name.to_string());
    }
    let f: Vec<&str> = f.iter().map(String::as_str).filter(|s| !s.is_empty()).collect();
    vec![format!("set -g @sidebar_fold '{}'", f.join("|")), REFRESH.into()]
}

pub mod agent;
pub mod group;
pub mod tab;
#[cfg(test)]
mod tests;
