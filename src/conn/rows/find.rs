//! The ssh process that is a row's connection (rows.rs): one told to reach the Host, and of those the one that holds its ports.
use super::{Host, In};
use crate::conn::procs::Proc;

/// An ssh (not a `-W` helper) told to reach `host`, as the config spells it: ssh reads a host name in any case.
pub fn to(p: &Proc, host: &str) -> bool {
    p.name == "ssh" && !p.helper && p.dest.eq_ignore_ascii_case(host)
}

/// The ssh that runs a Host: of those told to reach it the one holding most of its ports (an interactive `ssh tun-a`
/// beside the tunnel holds none), the oldest of those.
pub fn ssh<'a>(i: &'a In, h: &Host) -> Option<&'a Proc> {
    let held = |p: &Proc| h.fwds.iter().filter(|f| i.held.get(&p.pid).is_some_and(|v| v.contains(&f.port))).count();
    i.procs.iter().filter(|p| to(p, &h.name)).max_by_key(|p| (held(p), std::cmp::Reverse(p.start)))
}
