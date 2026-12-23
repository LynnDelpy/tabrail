//! The backup panel's rows (backup.rs): what a line of `@tabrail_backup`'s command is, the table of what was seen, what shows and in what order:
//! failed, late, running, ok, each state oldest first; the counts (`stat` lines) are the title. The table holds the `item` rows too, next to the
//! `backup` ones: the list is the backups (`view`), a backup's page its items (`items`, open.rs), and one whose `ref` names no backup is never asked for.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Failed,
    Late,
    Running,
    Ok,
}

impl State {
    pub fn parse(word: &str) -> Option<State> {
        [State::Failed, State::Late, State::Running, State::Ok].into_iter().find(|s| s.word() == word)
    }

    pub fn word(self) -> &'static str {
        ["failed", "late", "running", "ok"][self as usize]
    }
}

#[derive(Clone)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub ref_: String,
    pub state: State,
    pub since: i64,
    pub url: String,
    pub note: String,
    pub item: bool,   // an `item` row (its `ref_` is the id of its backup), else a `backup` row
    pub items: usize, // of a backup row: how many items name it (the table sets it)
}

#[derive(Default)]
pub struct Table {
    rows: Vec<Row>,
    pub stats: Vec<(String, String)>, // label and value, in the source's order
}

impl Table {
    /// What a refresh brought. `whole`: the command succeeded, so these are all the rows (and items); else they update and add to the
    /// ones kept. The counts are the newest that came. An id is one of its kind: a backup and an item may share it.
    pub fn update(&mut self, fresh: Vec<Row>, stats: Vec<(String, String)>, whole: bool) {
        let old = std::mem::take(&mut self.rows);
        let mut ids = HashSet::new();
        self.rows = fresh.into_iter().filter(|r| ids.insert((r.item, r.id.clone()))).collect();
        if !whole {
            self.rows.extend(old.into_iter().filter(|o| !ids.contains(&(o.item, o.id.clone()))));
        }
        let mut count: HashMap<&str, usize> = HashMap::new();
        self.rows.iter().filter(|r| r.item).for_each(|r| *count.entry(&r.ref_).or_default() += 1);
        let counts: Vec<usize> = self.rows.iter().map(|r| count.get(r.id.as_str()).copied().unwrap_or(0)).collect();
        self.rows.iter_mut().zip(counts).filter(|(r, _)| !r.item).for_each(|(r, n)| r.items = n);
        if whole || !stats.is_empty() {
            self.stats = stats;
        }
    }

    /// The rows of one kind in the order of the panel: by state, then oldest first.
    fn sorted(&self, item: bool, of: &str) -> Vec<&Row> {
        let mut shown: Vec<&Row> = self.rows.iter().filter(|r| r.item == item && (!item || r.ref_ == of)).collect();
        shown.sort_by_key(|r| (r.state as usize, r.since));
        shown
    }

    /// The backups, in the order of the panel: the list (no item is in it).
    pub fn view(&self) -> Vec<&Row> {
        self.sorted(false, "")
    }

    /// The items of the backup `id`, in the same order: the page Enter opens.
    pub fn items(&self, id: &str) -> Vec<&Row> {
        self.sorted(true, id)
    }

    /// `1 failed · 2 ok`
    pub fn title(&self) -> String {
        self.stats.iter().map(|(label, value)| format!("{value} {label}")).collect::<Vec<_>>().join(" · ")
    }
}

#[cfg(test)]
mod tests;
