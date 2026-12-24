//! The backup panel's lines (rows.rs): one per row, tab-separated, `kind`, `id`, `name`, `ref`, `state`, `since` (epoch seconds), then `url` and `note`
//! if there are any; more fields are ignored. `backup`: the backup (`backup-a`), what it covers (`daily, 41 hosts`), `failed`, `late`, `running` or `ok`,
//! the epoch its last run ended (a running one: started), a log or board, a note; `item`: a problem of a backup, in the same fields, its `ref` the id of
//! the `backup` row it belongs to (trimmed, as an id is) and its note why (open.rs lists them, rows.rs skips one whose row is not there); `stat`: a label and
//! a value (`failed`, `1`) for the title. Any other kind, a line with fewer fields, no id, a repeated one (of its kind: the first line that is a row, an
//! item or a count stands), a `since` that is no number (its fraction, `1766300000.5`, is dropped) or a state that is none of the four is skipped; control
//! characters are dropped, an empty name is the id. The panel never judges an age: `late` is the source's call, and a `since` is seconds.
use super::rows::{Row, State};
use std::collections::HashSet;

/// `text` without control characters: nothing a command prints steers the panel's terminal.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// An epoch in seconds, with or without a fraction (`date +%s.%N`): the fraction is dropped.
fn seconds(text: &str) -> Option<i64> {
    let (whole, fraction) = text.trim().split_once('.').unwrap_or((text.trim(), ""));
    fraction.bytes().all(|b| b.is_ascii_digit()).then(|| whole.parse().ok()).flatten()
}

/// The rows (the items among them: `Row.item`) and the counts `text` lists.
pub fn parse(text: &str) -> (Vec<Row>, Vec<(String, String)>) {
    let (mut rows, mut stats, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [kind, id, name, ref_, state, since, rest @ ..] = &f[..] else { continue };
        let id = clean(id).trim().to_string();
        if id.is_empty() || !matches!(*kind, "backup" | "stat" | "item") {
            continue; // no id, any other kind
        }
        let stat = *kind == "stat";
        let (state, since) = match (State::parse(state.trim()), seconds(since)) {
            (Some(state), Some(since)) => (Some(state), since),
            _ if stat => (None, 0), // a count's state and since mean nothing
            _ => continue,
        };
        if !seen.insert((*kind, id.clone())) {
            continue; // an id seen already, of its kind: the first stands (a line that is no row has not taken its id)
        }
        let (name, item) = (clean(name).trim().to_string(), *kind == "item");
        match state.filter(|_| !stat) {
            None => stats.push((name, clean(ref_))),
            Some(state) => rows.push(Row { name: if name.is_empty() { id.clone() } else { name }, id, ref_: if item { clean(ref_).trim().to_string() } else { clean(ref_) }, state, since,
                                           url: clean(rest.first().unwrap_or(&"")).trim().to_string(), note: clean(rest.get(1).unwrap_or(&"")).trim().to_string(), item, items: 0 }),
        }
    }
    (rows, stats)
}

/// The rows and counts of what a command printed, none if it printed lines and not one is a backup or a count (an error page, or items alone,
/// which would leave the list empty and the answer fresh): that is no answer, where nothing printed is an answer of no rows.
pub fn answer(text: &str) -> Option<(Vec<Row>, Vec<(String, String)>)> {
    let (rows, stats) = parse(text);
    (rows.iter().any(|r| !r.item) || !stats.is_empty() || text.trim().is_empty()).then_some((rows, stats))
}

#[cfg(test)]
mod tests;
