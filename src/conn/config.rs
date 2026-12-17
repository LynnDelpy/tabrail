//! The ssh config as text (conn.rs), never through `ssh -G`, which can run a `Match exec`: every Host with its forwards
//! (`DynamicForward`, `LocalForward`: the port each binds) and its `ProxyJump` hops. The file is `$TABRAIL_SSH_CONFIG`, else
//! `~/.ssh/config`; a missing one is no hosts. `Include` is not followed, a `Host` with a wildcard or a negation is no host,
//! and what comes before the first `Host` or under a `Match` belongs to none.
use super::clean::clean;
use std::{env, fs};

pub struct Fwd {
    pub port: u16,
    pub to: String, // `localhost:3389`, or `socks` for a DynamicForward
}

pub struct Host {
    pub name: String,
    pub fwds: Vec<Fwd>,
    pub jump: Vec<String>, // ProxyJump's hops, the user and port dropped
}

pub fn read() -> Vec<Host> {
    let path = env::var("TABRAIL_SSH_CONFIG").unwrap_or_else(|_| format!("{}/.ssh/config", env::var("HOME").unwrap_or_default()));
    fs::read_to_string(path).map(|text| parse(&text)).unwrap_or_default()
}

/// `[bind:]port` or `[::1]:port`: the port.
fn port(bind: &str) -> Option<u16> {
    bind.rsplit(':').next()?.parse().ok().filter(|p| *p > 0)
}

/// `user@jump:22` is `jump`.
fn hop(word: &str) -> &str {
    let w = word.rsplit_once('@').map_or(word, |(_, h)| h);
    w.strip_prefix('[').and_then(|v6| v6.split(']').next()).unwrap_or_else(|| w.split(':').next().unwrap_or(w))
}

pub fn parse(text: &str) -> Vec<Host> {
    let mut hosts: Vec<Host> = Vec::new();
    let mut at: Vec<usize> = Vec::new(); // the hosts the block under way sets
    for line in text.lines().map(clean) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once(|c: char| c.is_whitespace() || c == '=').unwrap_or((line, ""));
        let value = value.trim_start_matches(|c: char| c.is_whitespace() || c == '=').trim();
        match key.to_ascii_lowercase().as_str() {
            "host" => {
                at.clear();
                for name in value.split_whitespace().filter(|n| !n.contains(['*', '?', '!'])) {
                    at.push(hosts.iter().position(|h| h.name == name).unwrap_or_else(|| {
                        hosts.push(Host { name: name.into(), fwds: vec![], jump: vec![] });
                        hosts.len() - 1
                    }));
                }
            }
            "match" => at.clear(),
            "dynamicforward" => {
                if let Some(port) = port(value) {
                    at.iter().for_each(|&i| hosts[i].fwds.push(Fwd { port, to: "socks".into() }));
                }
            }
            "localforward" => {
                let mut w = value.split_whitespace();
                if let (Some(port), Some(to)) = (w.next().and_then(port), w.next()) {
                    at.iter().for_each(|&i| hosts[i].fwds.push(Fwd { port, to: to.into() }));
                }
            }
            "proxyjump" if !value.eq_ignore_ascii_case("none") => {
                let hops: Vec<String> = value.split(',').map(|h| hop(h.trim()).to_string()).filter(|h| !h.is_empty()).collect();
                for &i in &at {
                    if hosts[i].jump.is_empty() {
                        hosts[i].jump = hops.clone();
                    }
                }
            }
            _ => {}
        }
    }
    hosts
}

/// The hops a connection to `name` goes through, the first one first: a hop's own `ProxyJump` comes before it.
pub fn chain(hosts: &[Host], name: &str) -> Vec<String> {
    fn walk(hosts: &[Host], name: &str, out: &mut Vec<String>, depth: usize) {
        let Some(h) = hosts.iter().find(|h| h.name.eq_ignore_ascii_case(name)).filter(|_| depth < 8) else { return };
        for hop in &h.jump {
            walk(hosts, hop, out, depth + 1);
            if !out.contains(hop) {
                out.push(hop.clone());
            }
        }
    }
    let mut out = Vec::new();
    walk(hosts, name, &mut out, 0);
    out
}

#[cfg(test)]
mod tests;
