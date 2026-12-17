//! For the tests only (test/tabrail-test-lib sets it, procs.rs asks): with `TABRAIL_CONN_MARK` set, the connections panel looks only at the
//! processes whose command line has that word, which the tests' stand-ins (`tabrail-conn-fake`) add after their destination, so
//! the ssh processes of the machine a test runs on are no rows of it. Unset or empty, nothing is filtered. The word is only
//! compared: it and the rest of the command line reach no screen.
use std::env;

pub fn holds(mark: Option<&str>, words: &[String]) -> bool {
    mark.filter(|m| !m.is_empty()).map_or(true, |m| words.iter().any(|w| w == m))
}

/// Whether a process with these command line words is one to look at (procs.rs).
pub fn keeps(words: &[String]) -> bool {
    holds(env::var("TABRAIL_CONN_MARK").ok().as_deref(), words)
}

#[cfg(test)]
mod tests;
