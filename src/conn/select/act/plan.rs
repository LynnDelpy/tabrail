//! What `u` and `d` do on a row (act.rs), decided from the row, the key and the option's words alone: the command to run and the
//! question to ask first, or why nothing runs. `u` only where a tunnel is down (limit 45 s), `d` only where it is up or degraded
//! (15 s, after `stop NAME? y/n`, for the egress pair's ssh host `stop NAME? all egress leaves through it, y/n`).
use crate::conn::rows::{Kind, Row, State};
use crate::ctl::{self, Req};
use std::time::Duration;

pub fn plan(row: &Row, up: bool, cmd: &[String]) -> Result<(Req, Option<String>), String> {
    let host = row.host.clone().filter(|h| ctl::word(h)).ok_or_else(|| format!("{}: not an ssh host of the config", row.name))?;
    match (up, row.state) {
        (true, State::Down) | (false, State::Up | State::Degraded) => {}
        (true, s) => return Err(format!("{host}: already {}", if s == State::Up { "up" } else { "degraded" })),
        (false, _) => return Err(format!("{host}: already down")),
    }
    if cmd.is_empty() {
        return Err("no @tabrail_conn_ctl (README)".into());
    }
    let argv = cmd.iter().cloned().chain([if up { "up" } else { "down" }.into(), host.clone()]).collect();
    let (text, secs) = if up { (format!("starting {host}…"), 45) } else { (format!("stopping {host}…"), 15) };
    let all = if row.kind == Kind::Egress { " all egress leaves through it," } else { "" };
    Ok((Req { name: host.clone(), text, argv, limit: Duration::from_secs(secs) }, (!up).then(|| format!("stop {host}?{all} y/n"))))
}

#[cfg(test)]
mod tests;
