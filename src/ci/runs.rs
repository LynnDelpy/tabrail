//! The CI panel's runs (ci.rs): the command's lines parsed, the table of what was seen, what shows and in what order.
//! A line is `id`, `name`, `ref`, `stage` (may be empty), `start` (epoch seconds), `state` and `url`, tab-separated.
pub use super::parse::answer;
use std::collections::HashSet;

const KEEP: i64 = 7 * 24 * 3600; // seconds a finished run stays

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Running,
    Queued,
    Passed,
    Failed,
    Cancelled,
}

impl State {
    pub(super) fn parse(text: &str) -> Option<State> {
        let names = [("running", State::Running), ("queued", State::Queued), ("passed", State::Passed),
                     ("failed", State::Failed), ("cancelled", State::Cancelled)];
        names.iter().find(|(name, _)| *name == text).map(|(_, state)| *state)
    }

    /// The state as the lines name it.
    pub fn word(self) -> &'static str {
        match self {
            State::Running => "running",
            State::Queued => "queued",
            State::Passed => "passed",
            State::Failed => "failed",
            State::Cancelled => "cancelled",
        }
    }

    pub fn live(self) -> bool {
        matches!(self, State::Running | State::Queued)
    }
}

#[derive(Clone)]
pub struct Run {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub stage: String,
    pub start: i64,
    pub state: State,
    pub url: String,
    pub done: i64, // when it was first seen finished (0 while it runs)
}

#[derive(Default)]
pub struct Table {
    runs: Vec<Run>,
}

impl Table {
    /// What a refresh brought at `now`. `whole`: the command succeeded, so these are all the runs; else they update
    /// and add to the ones kept. A run is finished from the refresh that saw it so, one never seen running from its
    /// start: the format has no end time.
    pub fn update(&mut self, fresh: Vec<Run>, whole: bool, now: i64) {
        let old = std::mem::take(&mut self.runs);
        let mut ids = HashSet::new();
        self.runs = fresh.into_iter().filter(|r| ids.insert(r.id.clone())).map(|mut r| {
            r.done = match (r.state.live(), old.iter().find(|o| o.id == r.id)) {
                (true, _) => 0,
                (false, Some(o)) if !o.state.live() => o.done,
                (false, Some(_)) => now,
                (false, None) => r.start.min(now), // a start in the future (a clock off) must not keep it for ever
            };
            r
        }).collect();
        if !whole {
            self.runs.extend(old.into_iter().filter(|o| !ids.contains(&o.id)));
        }
        self.runs.retain(|r| r.state.live() || now - r.done < KEEP); // what is never shown again is not kept
    }

    /// The runs to show at `now`: running or queued, and finished for under 7 days; running first, the longest
    /// first, then queued, failed and the others, the newest first.
    pub fn view(&self, now: i64) -> Vec<&Run> {
        let mut shown: Vec<&Run> = self.runs.iter().filter(|r| r.state.live() || now - r.done < KEEP).collect();
        shown.sort_by_key(|r| match r.state {
            State::Running => (0, r.start),
            State::Queued => (1, r.start),
            State::Failed => (2, -r.done),
            _ => (3, -r.done),
        });
        shown
    }
}

#[cfg(test)]
mod tests;
