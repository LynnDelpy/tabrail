//! The network as conn.rs reads it, locally: the listening TCP sockets of the machine (`/proc/net/tcp`, `tcp6`: a port and
//! the inode of its socket, on any address, `127.0.0.1`, `::1` and `0.0.0.0` alike), the ports a process holds
//! (`/proc/PID/fd`, the user's own processes only), and the VPN interfaces (`$TABRAIL_NET_DIR`, else `/sys/class/net`, whose
//! `flags` file says up: IFF_UP and IFF_RUNNING, so a device left up with no carrier is down). Nothing connects to anything.
use std::collections::HashMap;
use std::{env, fs};

/// socket inode -> port, for every socket in LISTEN.
pub fn listening() -> HashMap<u64, u16> {
    let mut out = HashMap::new();
    for file in ["/proc/net/tcp", "/proc/net/tcp6"] {
        for line in fs::read_to_string(file).unwrap_or_default().lines().skip(1) {
            let f: Vec<&str> = line.split_whitespace().collect();
            let port = f.get(1).and_then(|a| a.rsplit(':').next()).and_then(|p| u16::from_str_radix(p, 16).ok());
            if let (Some("0A"), Some(port), Some(inode)) = (f.get(3).copied(), port, f.get(9).and_then(|i| i.parse().ok())) {
                out.insert(inode, port);
            }
        }
    }
    out
}

/// The listening ports process `pid` holds: its socket inodes (`socket:[123]`) among `listening`.
pub fn held(pid: u32, listening: &HashMap<u64, u16>) -> Vec<u16> {
    let mut ports: Vec<u16> = fs::read_dir(format!("/proc/{pid}/fd")).into_iter().flatten().flatten()
        .filter_map(|fd| fs::read_link(fd.path()).ok())
        .filter_map(|link| link.to_str()?.strip_prefix("socket:[")?.strip_suffix(']')?.parse::<u64>().ok())
        .filter_map(|inode| listening.get(&inode).copied()).collect();
    ports.sort_unstable();
    ports.dedup();
    ports
}

/// The VPN interfaces, `tun*`, `wg*`, `tailscale*` and `ppp*`, by name, with whether each is up (IFF_UP and IFF_RUNNING).
pub fn vpns() -> Vec<(String, bool)> {
    vpns_in(&env::var("TABRAIL_NET_DIR").unwrap_or_else(|_| "/sys/class/net".into()))
}

fn vpns_in(dir: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let name = e.file_name().into_string().ok()?;
        // tun0, wg-a, tailscale0, ppp0: the prefix, then nothing, a digit, `-` or `_` (not tunl0, the IPIP tunnel, which is no VPN)
        let vpn = ["tun", "wg", "tailscale", "ppp"].iter().any(|p| name.strip_prefix(p).is_some_and(|r| r.chars().next().map_or(true, |c| c.is_ascii_digit() || c == '-' || c == '_')));
        vpn.then_some(())?;
        let flags = fs::read_to_string(e.path().join("flags")).unwrap_or_default();
        let up = u64::from_str_radix(flags.trim().trim_start_matches("0x"), 16).is_ok_and(|f| f & 0x41 == 0x41);
        Some((name, up))
    }).collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests;
