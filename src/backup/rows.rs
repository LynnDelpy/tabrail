//! The backup panel's rows (backup.rs): what a line of `@tabrail_backup`'s command is, the table of what was seen, what shows and in what order:
//! failed, late, running, ok, each state oldest first; the counts (`stat` lines) are the title.
use std::collections::HashSet;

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
}

#[derive(Default)]
pub struct Table {
    rows: Vec<Row>,
    pub stats: Vec<(String, String)>, // label and value, in the source's order
}

impl Table {
    /// What a refresh brought. `whole`: the command succeeded, so these are all the rows; else they update and add to the
    /// ones kept. The counts are the newest that came.
    pub fn update(&mut self, fresh: Vec<Row>, stats: Vec<(String, String)>, whole: bool) {
        let old = std::mem::take(&mut self.rows);
        let mut ids = HashSet::new();
        self.rows = fresh.into_iter().filter(|r| ids.insert(r.id.clone())).collect();
        if !whole {
            self.rows.extend(old.into_iter().filter(|o| !ids.contains(&o.id)));
        }
        if whole || !stats.is_empty() {
            self.stats = stats;
        }
    }

    /// The rows in the order of the panel: by state, then oldest first.
    pub fn view(&self) -> Vec<&Row> {
        let mut shown: Vec<&Row> = self.rows.iter().collect();
        shown.sort_by_key(|r| (r.state as usize, r.since));
        shown
    }

    /// `1 failed · 2 ok`
    pub fn title(&self) -> String {
        self.stats.iter().map(|(label, value)| format!("{value} {label}")).collect::<Vec<_>>().join(" · ")
    }
}

#[cfg(test)]
mod tests;
