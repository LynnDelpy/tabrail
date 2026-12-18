//! What `r` and `c` do to a run (select/act.rs), from the run, the key and the command: the request to run, with the question
//! to ask before it, or the reason nothing runs.
use crate::ci::{open::url_ok, runs::Run};
use crate::ctl::Req;
use std::time::Duration;

/// `NAME` as a row shows the run (name and branch), cut to `room` columns.
fn name(run: &Run, room: usize) -> String {
    format!("{} {}", run.name, run.branch).trim().chars().take(room.max(1)).collect()
}

/// `CMD VERB URL` for `run` on `key`: `r` restarts a run that is over (30 s), `c` stops one that runs or waits (15 s, after
/// `stop NAME? y/n`). `cmd` is `@tabrail_ci_ctl`'s words (none: unset), `width` the panel's.
pub fn plan(run: &Run, key: char, cmd: Option<&Vec<String>>, width: usize) -> Result<(Req, Option<String>), String> {
    let (long, name) = (name(run, width.saturating_sub(13)), name(run, (width / 3).max(8))); // `restarting NAME…` fits the row, and a message
    let stop = key == 'c'; // (`NAME: failed (code 3): …`) keeps room for its reason
    if stop != run.state.live() {
        return Err(if stop { format!("{name}: already {}", run.state.word()) } else { format!("{name}: still {}", run.state.word()) });
    }
    let Some(cmd) = cmd else { return Err("no @tabrail_ci_ctl (README)".into()) };
    if !url_ok(&run.url) {
        return Err(format!("{name}: the run has no URL"));
    }
    let (verb, secs, text) = if stop { ("cancel", 15, "stopping") } else { ("rerun", 30, "restarting") };
    let argv = cmd.iter().cloned().chain([verb.to_string(), run.url.clone()]).collect();
    let req = Req { text: format!("{text} {long}…"), name, argv, limit: Duration::from_secs(secs) };
    Ok((req, stop.then(|| format!("stop {long}? y/n"))))
}

#[cfg(test)]
mod tests;
