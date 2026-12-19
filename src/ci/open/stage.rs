//! The open run's stages (open.rs): what `CMD detail URL` prints, one stage per line, tab-separated: `name`, `state` (as the
//! CI lines name it: `running` for the current one, `queued`, `passed`, `failed`, `cancelled`) and `seconds` (how long it has
//! run, or ran).
use super::clean::strip;
use crate::ci::runs::State;

const MOST: usize = 500; // stages kept

pub struct Stage {
    pub name: String,
    pub state: State,
    pub secs: i64,
}

/// The stages `text` lists. A line that is no stage (too few fields, a state not named above, seconds that are no number)
/// is skipped; none if it printed lines and not one is a stage (an error page), where nothing printed is no stages.
pub fn parse(text: &str) -> Option<Vec<Stage>> {
    let stages: Vec<Stage> = text.lines().filter_map(|line| {
        let mut f = line.split('\t');
        let (name, state, secs) = (f.next()?, f.next()?, f.next()?);
        Some(Stage { name: strip(name), state: State::parse(state.trim())?, secs: secs.trim().parse::<i64>().ok()?.clamp(0, 10_000_000) })
    }).take(MOST).collect();
    (!stages.is_empty() || text.trim().is_empty()).then_some(stages)
}

#[cfg(test)]
mod tests;
