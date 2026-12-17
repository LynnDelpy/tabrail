//! The connections panel's rows (conn.rs), from what scan.rs read: the egress pair pinned first (a name and the port it listens
//! on, up if anything does), then the tunnels of the ssh config (a Host with a forward: up if an ssh names it and holds every
//! port it forwards, degraded if one is not held, down if none runs), the VPN interfaces and the interactive sessions (an ssh to
//! any other host, its tab where a pane is its ancestor), up and degraded ones by name, then the down ones. A `-W` helper has no
//! row, its hop is in the chain of the host that names it. Names and ports only: nothing of a command line is kept.
use super::config::{chain, Host};
use super::procs::Proc;
use crate::ssh::host;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Egress, Tunnel, Vpn, Session }

#[derive(Clone, Copy, PartialEq)]
pub enum State { Up, Degraded, Down }

pub struct Row {
    pub key: String, // what the selection follows
    pub name: String,
    pub kind: Kind,
    pub state: State,
    pub port: Option<u16>,                // the main one
    pub start: i64,                       // of its process: epoch seconds, 0 for none
    pub pid: u32,
    pub chain: Vec<String>,               // the hops, the first first
    pub fwds: Vec<(u16, String, bool)>,   // port, target, whether it is held
    pub tab: Option<(String, String)>,    // a session's tab: window id and name
}

pub struct In<'a> {
    pub hosts: &'a [Host],
    pub egress: &'a [(String, u16)],
    pub procs: &'a [Proc],                           // oldest first
    pub held: &'a HashMap<u32, Vec<u16>>,            // the listening ports of each
    pub listening: &'a HashSet<u16>,                 // everyone's
    pub vpns: &'a [(String, bool)],
    pub tabs: &'a HashMap<u32, (String, String)>,    // a session's pid to its tab
}

fn row(key: String, name: &str, kind: Kind, state: State) -> Row {
    Row { key, name: name.into(), kind, state, port: None, start: 0, pid: 0, chain: vec![], fwds: vec![], tab: None }
}

/// An ssh (not a `-W` helper) told to reach `host`, as the config spells it: ssh reads a host name in any case.
fn to(p: &Proc, host: &str) -> bool {
    p.name == "ssh" && !p.helper && p.dest.eq_ignore_ascii_case(host)
}

/// The ssh that runs a Host: of those told to reach it the one holding most of its ports (an interactive `ssh tun-a`
/// beside the tunnel holds none), the oldest of those.
fn ssh<'a>(i: &'a In, h: &Host) -> Option<&'a Proc> {
    let held = |p: &Proc| h.fwds.iter().filter(|f| i.held.get(&p.pid).is_some_and(|v| v.contains(&f.port))).count();
    i.procs.iter().filter(|p| to(p, &h.name)).max_by_key(|p| (held(p), std::cmp::Reverse(p.start)))
}

fn egress(i: &In, name: &str, port: u16) -> Row {
    let holder = i.procs.iter().find(|p| (p.name == name || to(p, name)) && i.held.get(&p.pid).is_some_and(|h| h.contains(&port)));
    let up = i.listening.contains(&port);
    let mut r = row(format!("e{name}"), name, Kind::Egress, if up { State::Up } else { State::Down });
    (r.port, r.chain, r.fwds) = (Some(port), chain(i.hosts, name), vec![(port, String::new(), up)]);
    (r.pid, r.start) = holder.map_or((0, 0), |p| (p.pid, p.start));
    r
}

fn tunnel(i: &In, h: &Host) -> Row {
    let p = ssh(i, h);
    let held = p.and_then(|p| i.held.get(&p.pid));
    let fwds: Vec<_> = h.fwds.iter().map(|f| (f.port, f.to.clone(), held.is_some_and(|h| h.contains(&f.port)))).collect();
    let state = match p {
        None => State::Down,
        Some(_) if fwds.iter().all(|f| f.2) => State::Up,
        Some(_) => State::Degraded,
    };
    let mut r = row(format!("t{}", h.name), &h.name, Kind::Tunnel, state);
    (r.port, r.chain, r.fwds) = (h.fwds.first().map(|f| f.port), chain(i.hosts, &h.name), fwds);
    (r.pid, r.start) = p.map_or((0, 0), |p| (p.pid, p.start));
    r
}

fn session(i: &In, p: &Proc) -> Row {
    let mut r = row(format!("s{}", p.pid), &format!("ssh {}", host(&p.dest)), Kind::Session, State::Up);
    (r.pid, r.start, r.chain, r.tab) = (p.pid, p.start, chain(i.hosts, &p.dest), i.tabs.get(&p.pid).cloned());
    r
}

pub fn build(i: &In) -> Vec<Row> {
    let pinned: Vec<&str> = i.egress.iter().map(|(n, _)| n.as_str()).collect();
    let mut rows: Vec<Row> = i.egress.iter().map(|(n, p)| egress(i, n, *p)).collect();
    let mut rest: Vec<Row> = i.hosts.iter().filter(|h| !h.fwds.is_empty() && !pinned.contains(&h.name.as_str())).map(|h| tunnel(i, h)).collect();
    let tunnels = |d: &str| pinned.iter().any(|n| n.eq_ignore_ascii_case(d)) || i.hosts.iter().any(|h| h.name.eq_ignore_ascii_case(d) && !h.fwds.is_empty());
    rest.extend(i.procs.iter().filter(|p| p.name == "ssh" && !p.helper && !p.dest.is_empty() && !tunnels(&p.dest)).map(|p| session(i, p)));
    rest.extend(i.vpns.iter().map(|(n, up)| row(format!("v{n}"), n, Kind::Vpn, if *up { State::Up } else { State::Down })));
    rest.sort_by_key(|r| (r.state == State::Down, r.name.to_lowercase(), r.pid));
    rows.extend(rest);
    rows
}

#[cfg(test)]
mod tests;
