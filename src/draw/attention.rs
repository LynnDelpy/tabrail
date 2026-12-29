//! Look story 7: the needs-you mark on a line that hides a chat. A folded group's header (head.rs `marked`) and a scroll marker (view/marker.rs) end in the mark of
//! look/class.rs when a tab they hide holds a chat that needs the user (`class::of`: waiting, or a refused push or merge) and is not the shown tab; a folded header
//! counts its own tabs and those of every group below it, and a marker's range holds the rows it covers and the headers in it that are folded. Nothing is drawn
//! for another class, and no row is added: the mark is part of the line. All of it lazy: the pass over the tabs waits for the first folded header or scroll marker that
//! asks, and the settings file's `Status marks` (`shapes`) for the first hidden chat that needs the user (whether or not a narrow header then draws the mark), so a frame
//! with nothing folded, nothing scrolled or no such chat reads no file, and the closure runs once at most.
use crate::draw::Row;
use crate::groups::{self, Group};
use crate::look::class::{self, Class};
use crate::model::Tab;
#[cfg(test)]
use std::cell::Cell;
use std::{cell::OnceCell, collections::HashSet};

/// The mark's glyph and palette key (`class::mark`).
pub type Mark = (&'static str, &'static str);

#[cfg(test)]
thread_local! { pub(super) static PASSES: Cell<usize> = const { Cell::new(0) }; } // the passes over the tabs this thread's test made (draw/tests/attention/cost.rs)

pub struct Marks<'a> {
    tabs: &'a [Tab],
    groups: &'a [Group],
    folded: &'a HashSet<String>,
    now: i64,
    shapes: &'a dyn Fn() -> bool,
    hot: OnceCell<(HashSet<&'a str>, HashSet<&'a str>)>, // the tabs that need the user and are not in view (ids), and the groups that hold them
    mark: OnceCell<Mark>,
}

impl<'a> Marks<'a> {
    pub fn new(tabs: &'a [Tab], groups: &'a [Group], folded: &'a HashSet<String>, now: i64, shapes: &'a dyn Fn() -> bool) -> Self {
        Marks { tabs, groups, folded, now, shapes, hot: OnceCell::new(), mark: OnceCell::new() }
    }

    /// The one pass over the tabs: those whose chat needs the user, but not the shown tab's (it is in front of the user).
    fn hot(&self) -> &(HashSet<&'a str>, HashSet<&'a str>) {
        self.hot.get_or_init(|| {
            #[cfg(test)]
            PASSES.with(|p| p.set(p.get() + 1));
            let mut hot = (HashSet::new(), HashSet::new());
            for t in self.tabs.iter().filter(|t| !t.current && class::of(t, self.now) == Some(Class::NeedsYou)) {
                (hot.0.insert(t.id.as_str()), hot.1.insert(t.group.as_str()));
            }
            hot
        })
    }

    /// Whether group `i` is folded over a tab that needs the user, in it or in a group below it.
    fn hides(&self, i: usize) -> bool {
        self.folded.contains(&self.groups[i].name)
            && self.groups[i..groups::subtree(self.groups, i).end].iter().any(|g| self.hot().1.contains(g.name.as_str()))
    }

    /// The mark for the header of group `i`, none unless it is folded over such a tab.
    pub fn header(&self, i: usize) -> Option<Mark> {
        self.hides(i).then(|| self.mark())
    }

    /// The mark for a scroll marker whose range is `rows`: none unless one of them is such a tab's, or a folded header's that hides one.
    pub fn rows(&self, rows: &[Row]) -> Option<Mark> {
        let hot = |r: &Row| match r {
            Row::Tab(id) => self.hot().0.contains(id.as_str()),
            Row::Group(name, ..) => groups::find(self.groups, name).is_some_and(|i| self.hides(i)),
            Row::Nothing => false,
        };
        rows.iter().any(hot).then(|| self.mark())
    }

    fn mark(&self) -> Mark {
        *self.mark.get_or_init(|| class::mark(Class::NeedsYou, (self.shapes)()))
    }
}
