//! The processes conn.rs looks at, from /proc as the user's own (`comm` to pick, then `cmdline` and `stat`): every `ssh` with
//! the host it was told to reach, and a process of another name asked for (privoxy). A command line is read for its words
//! only: the host (the first word that is no option and no option's value, as ssh itself reads it) and whether it is a
//! ProxyJump's `-W` helper. Nothing else of it is kept, so no `-i` path and no token can reach the screen. Never runs a program.
use super::clean::clean;
use crate::ssh::{address, VALUED};
use std::{fs, io::Read, os::unix::fs::MetadataExt};

pub struct Proc {
    pub pid: u32,
    pub name: String, // argv[0]'s last part
    pub dest: String, // the host an ssh was told to reach, as the config names hosts (the user and port dropped, its domain kept); empty for any other
    pub helper: bool, // ssh -W: a jump host's plumbing
    pub start: i64,   // epoch seconds
}

/// The words of a command line: NUL separated, or one title with spaces (a process that rewrote its own, as the tests'
/// stand-ins do).
pub fn words(raw: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(raw);
    let mut w: Vec<String> = text.split('\0').filter(|s| !s.is_empty()).map(String::from).collect();
    if w.len() == 1 {
        w = w[0].split_whitespace().map(String::from).collect();
    }
    w
}

/// The host and whether `-W` is among the options of ssh's words (argv[0] first).
pub fn ssh(words: &[String]) -> (String, bool) {
    let mut helper = false;
    let mut args = words.iter().skip(1);
    while let Some(arg) = args.next() {
        let Some(flags) = arg.strip_prefix('-').filter(|f| !f.is_empty()) else { return (clean(address(arg)), helper) };
        if let Some((i, c)) = flags.char_indices().find(|(_, c)| VALUED.contains(*c)) {
            helper |= c == 'W';
            if i + 1 == flags.len() {
                args.next(); // the value is the next word
            }
        }
    }
    (String::new(), helper)
}

/// (parent pid, start in clock ticks since boot) of a process: the fields after the `)` that ends its name.
pub fn stat(pid: u32) -> Option<(u32, u64)> {
    let text = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let f: Vec<&str> = text.rsplit_once(')')?.1.split_whitespace().collect();
    Some((f.get(1)?.parse().ok()?, f.get(19)?.parse().ok()?))
}

/// The pids above `pid`, nearest first.
pub fn ancestors(pid: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut at = pid;
    while out.len() < 64 {
        match stat(at) {
            Some((parent, _)) if parent > 1 => out.push(parent),
            _ => break,
        }
        at = *out.last().unwrap_or(&1);
    }
    out
}

/// The user's ssh processes and those named in `also`, oldest first. Ticks are 100 a second (USER_HZ on Linux).
pub fn scan(now: i64, also: &[String]) -> Vec<Proc> {
    let me = fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(u32::MAX);
    let up: f64 = fs::read_to_string("/proc/uptime").ok().and_then(|t| t.split(' ').next()?.parse().ok()).unwrap_or(0.0);
    let mut out = Vec::new();
    for e in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
        if e.metadata().map_or(true, |m| m.uid() != me) {
            continue;
        }
        // the cheap look first: `comm` (the name the kernel keeps, 15 characters; a process that retitled itself, as the tests'
        // stand-ins do, has the title's head) costs no read of the process's memory, which a command line does
        let comm = fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        let comm = comm.trim_end();
        if !comm.starts_with("ssh") && !also.iter().any(|a| a.starts_with(comm) || comm.starts_with(a.as_str())) {
            continue;
        }
        let mut raw = Vec::new();
        let _ = fs::File::open(format!("/proc/{pid}/cmdline")).and_then(|f| f.take(4096).read_to_end(&mut raw));
        let w = words(&raw);
        let name = w.first().map_or("", |a| a.rsplit('/').next().unwrap_or(a)).to_string();
        if (name != "ssh" && !also.contains(&name)) || !mark::keeps(&w) {
            continue;
        }
        let (dest, helper) = if name == "ssh" { ssh(&w) } else { (String::new(), false) };
        let start = stat(pid).map_or(0, |(_, ticks)| now - (up - ticks as f64 / 100.0).max(0.0) as i64);
        out.push(Proc { pid, name, dest, helper, start });
    }
    out.sort_by_key(|p| (p.start, p.pid));
    out
}

mod mark;
#[cfg(test)]
mod tests;
