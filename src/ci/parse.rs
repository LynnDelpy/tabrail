//! The CI panel's lines (runs.rs): the format, one run per line, tab-separated: `id`, `name`, `ref`, `stage` (may be empty), `start`
//! (epoch seconds), `state` and `url`, and what a command's output makes of it.
use super::runs::{Run, State};

/// `text` without control characters: nothing a command prints steers the panel's terminal.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// The runs `text` lists; a line that is no run (too few fields, no id, a start that is no number, a state
/// not named above) is skipped.
pub fn parse(text: &str) -> Vec<Run> {
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        let [id, name, branch, stage, start, state, rest @ ..] = &f[..] else { return None };
        Some(Run { id: clean(id).trim().to_string(), name: clean(name), branch: clean(branch), stage: clean(stage),
                   start: start.trim().parse().ok()?, state: State::parse(state.trim())?,
                   url: clean(rest.first().unwrap_or(&"")).trim().to_string(), done: 0 })
    }).filter(|r| !r.id.is_empty()).collect()
}

/// The runs of what a command printed, none if it printed lines and not one is a run (an error page, another format):
/// that is no answer, where nothing printed is an answer of no runs.
pub fn answer(text: &str) -> Option<Vec<Run>> {
    let runs = parse(text);
    (!runs.is_empty() || text.trim().is_empty()).then_some(runs)
}

#[cfg(test)]
mod tests;
