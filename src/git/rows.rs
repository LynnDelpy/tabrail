//! The git panel's rows (git.rs): what a line of `@tabrail_git`'s command is, the table of what was seen, what shows and in
//! what order: the pull requests first (waiting for review, failing, changes requested, approved, pending, open, draft), then
//! the local repos (dirty, ahead, behind, diverged), each state oldest first; the counts (`stat` lines) are the title.
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Review,
    Failing,
    Changes,
    Approved,
    Pending,
    Open,
    Draft,
    Dirty,
    Ahead,
    Behind,
    Diverged,
}

impl State {
    /// The state a line names for a `pr` (the first seven) or a `repo` (the last four).
    pub fn parse(kind: &str, word: &str) -> Option<State> {
        let names: [(&str, State); 7] = [("review", State::Review), ("failing", State::Failing), ("changes", State::Changes),
                                         ("approved", State::Approved), ("pending", State::Pending), ("open", State::Open), ("draft", State::Draft)];
        let repos: [(&str, State); 4] = [("dirty", State::Dirty), ("ahead", State::Ahead), ("behind", State::Behind), ("diverged", State::Diverged)];
        let all: &[(&str, State)] = if kind == "pr" { &names } else { &repos };
        all.iter().find(|(w, _)| *w == word).map(|(_, s)| *s)
    }

    pub fn word(self) -> &'static str {
        ["review", "failing", "changes", "approved", "pending", "open", "draft", "dirty", "ahead", "behind", "diverged"][self as usize]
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

impl Row {
    /// What a row is told apart by: its id within its kind (a pull request and a repo may share a name).
    fn key(&self) -> (bool, String) {
        (self.state as usize >= State::Dirty as usize, self.id.clone())
    }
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
        self.rows = fresh.into_iter().filter(|r| ids.insert(r.key())).collect();
        if !whole {
            self.rows.extend(old.into_iter().filter(|o| !ids.contains(&o.key())));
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

    /// `3 PRs · 1 to review · 2 dirty`
    pub fn title(&self) -> String {
        self.stats.iter().map(|(label, value)| format!("{value} {label}")).collect::<Vec<_>>().join(" · ")
    }
}

#[cfg(test)]
mod tests;
