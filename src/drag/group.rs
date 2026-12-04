//! drag.rs: a group's row let go where its ghost stood (ghost/group.rs). Its whole tree moves in the
//! groups file to exactly that spot: into the group the ghost was indented to (or top level), before
//! the group whose row it stood on (or last there), its lines re-indented 2 spaces per level
//! (tabrail-groups place). At its own place, and for Default, which never moves, nothing runs.
use crate::ghost::Spot;
use crate::groups::{self, Group};
use crate::menu::clean;

/// The tmux command for group `src` let go at `spot`, if any.
pub fn drop(src: &str, spot: Option<&Spot>, groups: &[Group], grouper: &str) -> Vec<String> {
    let Some(Spot::Tree(parent, before)) = spot.filter(|&s| home(groups, src).as_ref() != Some(s)) else {
        return vec![];
    };
    let (p, b) = (parent.clone().unwrap_or_default(), before.clone().unwrap_or_default());
    // only names that pass into the quotes unchanged: a cleaned name could match another group
    let plain = |n: &str| clean(n) == n && !n.contains('`');
    let own = [p.as_str(), b.as_str()].iter().any(|n| inside(groups, src, n)); // never into its own tree
    match src != "Default" && !own && groups::find(groups, src).is_some() && [src, &p, &b].iter().all(|n| plain(n)) {
        true => vec![format!("run-shell -b '{grouper} place \"{src}\" \"{p}\" \"{b}\"'")],
        false => vec![],
    }
}

/// Whether `n` is `src` itself or one of its subgroups: a tree never moves into itself (the writer
/// refuses it too, and no ghost shows there, its own rows being no part of the list it stands in).
fn inside(groups: &[Group], src: &str, n: &str) -> bool {
    let (Some(s), Some(i)) = (groups::find(groups, src), groups::find(groups, n)) else { return false };
    (s..groups::subtree(groups, s).end).contains(&i)
}

/// Where group `src` is: in its parent (None top-level), before its next sibling in the file (None
/// last in it). Default is no sibling of anyone: groups.rs appends it to every file.
pub fn home(groups: &[Group], src: &str) -> Option<Spot> {
    let i = groups::find(groups, src)?;
    let parent = groups::parent(groups, i).map(|p| groups[p].name.clone());
    let next = groups.get(groups::subtree(groups, i).end);
    let before = next.filter(|g| g.depth == groups[i].depth && g.name != "Default").map(|g| g.name.clone());
    Some(Spot::Tree(parent, before))
}
