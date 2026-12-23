//! The backup panel's lines (rows.rs): one per row, tab-separated, `kind`, `id`, `name`, `ref`, `state`, `since` (epoch seconds), then `url` and `note`
//! if there are any; more fields are ignored. `backup`: the backup (`backup-a`), what it covers (`daily, 41 hosts`), `failed`, `late`, `running` or `ok`,
//! the epoch its last run ended (a running one: started), a log or board, a note; `stat`: a label and a value (`failed`, `1`) for the title. Any other
//! kind, a line with fewer fields, no id, a repeated one (of its kind: the first stands), a `since` that is no number or a state that is none of the four
//! is skipped; control characters are dropped. The panel never judges an age: `late` is the source's call.
use super::rows::{Row, State};
use std::collections::HashSet;

/// `text` without control characters: nothing a command prints steers the panel's terminal.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// The rows and the counts `text` lists.
pub fn parse(text: &str) -> (Vec<Row>, Vec<(String, String)>) {
    let (mut rows, mut stats, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [kind, id, name, ref_, state, since, rest @ ..] = &f[..] else { continue };
        let id = clean(id).trim().to_string();
        if id.is_empty() || !matches!(*kind, "backup" | "stat") || !seen.insert((*kind == "stat", id.clone())) {
            continue; // no id, any other kind, an id seen already
        }
        if *kind == "stat" {
            stats.push((clean(name), clean(ref_)));
            continue;
        }
        let (Some(state), Ok(since)) = (State::parse(state.trim()), since.trim().parse()) else { continue };
        rows.push(Row { id, name: clean(name), ref_: clean(ref_), state, since,
                        url: clean(rest.first().unwrap_or(&"")).trim().to_string(), note: clean(rest.get(1).unwrap_or(&"")) });
    }
    (rows, stats)
}

/// The rows and counts of what a command printed, none if it printed lines and not one is a row or a count (an error page):
/// that is no answer, where nothing printed is an answer of no rows.
pub fn answer(text: &str) -> Option<(Vec<Row>, Vec<(String, String)>)> {
    let (rows, stats) = parse(text);
    (!rows.is_empty() || !stats.is_empty() || text.trim().is_empty()).then_some((rows, stats))
}

#[cfg(test)]
mod tests;
