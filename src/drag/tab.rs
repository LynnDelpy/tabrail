//! drag.rs: a tab let go where its ghost stood (ghost.rs). It joins that group (@group) at that place
//! among the group's tabs: right after the tab above the ghost, first in an unfolded group, last in a
//! folded one (move-window next to its neighbour there, then the windows numbered 1, 2, 3 … again); a
//! group without tabs of its own only gives it its name. At its own place nothing runs.
use super::REFRESH;
use crate::ghost::Spot;
use crate::menu::clean;
use crate::model::Tab;

/// The tmux commands for tab `src` let go at `spot`.
pub fn drop(src: &str, spot: Option<&Spot>, tabs: &[Tab]) -> Vec<String> {
    let Some(spot) = spot.filter(|&s| home(tabs, src).as_ref() != Some(s)) else { return vec![] };
    let own = |g: &str| tabs.iter().filter(|t| t.group == g && t.id != src).map(|t| t.id.clone()).collect::<Vec<_>>();
    let (group, next) = match spot {
        Spot::After(id) => match tabs.iter().find(|t| &t.id == id) {
            Some(t) if !t.dash => (t.group.clone(), Some(("-a", id.clone()))),
            _ => return vec![], // gone, or the pinned dashboard: nothing drops after it
        },
        Spot::First(g) => (g.clone(), own(g).first().map(|id| ("-b", id.clone()))),
        Spot::Last(g) => (g.clone(), own(g).last().map(|id| ("-a", id.clone()))),
        Spot::Tree(..) => return vec![], // a group's spot, never a tab's
    };
    if !tabs.iter().any(|t| t.id == src && !t.dash) { // the dashboard is never moved
        return vec![];
    }
    let mut cmds = vec![format!("set -w -t {src} @group '{}'", clean(&group))];
    if let Some((side, to)) = next {
        cmds.push(format!("move-window {side} -s {src} -t {to}"));
        cmds.push(format!("move-window -r -t {src}"));
    }
    cmds.push(REFRESH.into());
    cmds
}

/// Where tab `src` is: right after the tab above it in its group, else first in it.
pub fn home(tabs: &[Tab], src: &str) -> Option<Spot> {
    let i = tabs.iter().position(|t| t.id == src)?;
    let group = &tabs[i].group;
    Some(match tabs[..i].iter().rfind(|t| &t.group == group) {
        Some(t) => Spot::After(t.id.clone()),
        None => Spot::First(group.clone()),
    })
}
