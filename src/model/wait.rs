//! What a refused push or merge leaves on a chat's pane (`@gate_wait`, written by tabrail-gate's `gate_wait`): `COUNT;REPO` for commits that wait, `merge;REPO` for a
//! refused merge, which has no count. Display only: nothing here writes the option. The sidebar's row draws `mark`, the agents panel's row `note`.

#[derive(Debug, PartialEq)]
pub enum Wait {
    Push(u64), // commits no remote has, 1 or more: a count of 0 unsets the option
    Merge,
}

/// The option's value, strictly (as progress::parse reads `@progress`): a count of digits above 0 (no leading zero), or `merge`, then `;` and a REPO, which is the rest (a path may hold
/// a `;`) and is not empty and has no control character. Anything else, a bare number included, is no wait.
pub fn parse(raw: &str) -> Option<Wait> {
    let (what, repo) = raw.split_once(';')?;
    if repo.is_empty() || repo.chars().any(char::is_control) {
        return None;
    }
    if what == "merge" {
        return Some(Wait::Merge);
    }
    let plain = !what.is_empty() && what.bytes().all(|b| b.is_ascii_digit()) && !(what.len() > 1 && what.starts_with('0'));   // as the writer prints it
    let n = if plain { what.parse::<u64>().ok() } else { None }?;
    (n > 0).then_some(Wait::Push(n))
}

impl Wait {
    /// ` ⇡2`, ` ⇡+` from ten, ` ⇡` for a merge: with its blank in front, as the pane count's mark has (row.rs).
    pub fn mark(&self) -> String {
        match self {
            Wait::Push(n) if *n < 10 => format!(" ⇡{n}"),
            Wait::Push(_) => " ⇡+".into(),
            Wait::Merge => " ⇡".into(),
        }
    }

    /// The agents panel's note: the exact count, whatever the mark says.
    pub fn note(&self) -> String {
        match self {
            Wait::Push(1) => "push blocked, 1 commit".into(),
            Wait::Push(n) => format!("push blocked, {n} commits"),
            Wait::Merge => "merge blocked".into(),
        }
    }
}

#[cfg(test)]
mod tests;
