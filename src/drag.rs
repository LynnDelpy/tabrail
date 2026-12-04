//! The left button, acting on the release. Pressing and letting go on the same tab goes there, on the
//! same group's row folds or unfolds it, both on its time or the ▷ a row without one has (the columns
//! draw reports) stops or starts its timer (tabrail-timer toggle), both on its + opens the name field
//! for a new subgroup of it (tabrail-name sub: this sidebar's control client has no screen for the
//! popup, so tabrail-name finds the terminal showing its tab by its pane). A tab moved off its row
//! shows its ghost where it would land (ghost.rs) and goes there when let go (tab.rs); let go at its
//! own place, nothing. A group's row let go over another row moves the group with its tree in the
//! groups file, nested into a group or among its siblings (group.rs). Nothing switches before the
//! release: the release must reach this same sidebar, which only the current tab shows.
use crate::draw::Row;
use crate::ghost::Spot;
use crate::groups::Group;
use crate::input::Click;
use crate::menu::{clean, Place};
use crate::model::Tab;
use std::collections::HashSet;

const REFRESH: &str = "set-buffer -b sidebar-refresh x"; // the other sidebars redraw on it

/// A left press until its release: the row, column and tab or group pressed; the pointer's row once
/// it was off that row (a tab's ghost shows from then on) and where the ghost stands (ghost.rs). It
/// ends early, with nothing on its release, when it leaves the sidebar or its tab is hidden (turn.rs).
pub struct Drag {
    pub row: usize,
    pub col: usize,
    pub what: Row,
    pub at: Option<usize>,
    pub spot: Option<Spot>,
}

impl Drag {
    /// The pointer is on `row`: from its first move off the pressed row, the ghost follows it.
    pub fn to(&mut self, row: usize) {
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
            Some(r @ (Row::Tab(_) | Row::Group(..))) =>
                Some(Drag { row: click.row, col: click.col, what: r.clone(), at: None, spot: None }),
            _ => None,
        };
        return vec![];
    }
    let on = |col: usize, time: Option<(usize, usize)>| time.is_some_and(|(a, b)| (a..=b).contains(&col));
    let same = |name: &str| matches!(row, Some(Row::Group(g, ..)) if g == name); // the pressed group's row
    let Some(Drag { row: from, col, what, at, spot }) = drag.take() else { return vec![] };
    match what {
        Row::Tab(src) if at.is_some() => tab::drop(&src, spot.as_ref(), tabs),
        Row::Tab(src) => vec![format!("select-window -t {src}")],
        // both on the time or ▷ as it was at the press; a name clean() changes folds, as its menu has no
        // timer items (the cleaned name would key another group's timer); tabrail-timer redraws all
        Row::Group(src, time, _) if from == click.row && on(col, time) && on(click.col, time) && clean(&src) == src =>
            vec![format!("run-shell -b \"{} toggle '{src}'\"", p.timer)],
        // both on the + as it was at the press, on that group's row (no + on Default or a name clean()
        // changes); no CLIENT: tabrail-name finds the terminal by the pane, %12 written p12
        Row::Group(src, _, Some(plus)) if from == click.row && col == plus && click.col == plus && same(&src) =>
            vec![format!("run-shell -b \"{} sub '{src}' '' '' {}\"", p.namer, p.pane.replace('%', "p"))],
        Row::Group(src, ..) if from == click.row => fold(&src, folded),
        Row::Group(src, ..) => group::drop_on(&src, (row, click.col), tabs, groups, p.grouper),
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

mod group;
pub mod tab;
#[cfg(test)]
mod tests;
