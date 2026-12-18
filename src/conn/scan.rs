//! What the connections panel reads of the machine (conn.rs), once a scan: the egress option, the ssh config, the user's
//! ssh processes from /proc, the ports each holds, the VPN interfaces, and, only when a session is running, the session's
//! panes, whose pids say which tab an ssh belongs to (a pane's pid is the ssh's own or an ancestor). Local and read-only:
//! the scan runs no program (only a key does: ctl.rs), makes no connection and sends tmux one `display` and at most one `list-panes`.
use super::clean::clean;
use super::rows::{build, In, Row};
use super::{config, net, procs};
use crate::control::Tmux;
use std::collections::{HashMap, HashSet};

/// `@tabrail_egress`, `name:port` words (jump:5050 privoxy:8118 when it names none).
pub fn egress(option: &str) -> Vec<(String, u16)> {
    let option = clean(option);
    let words: Vec<(String, u16)> = option.split_whitespace().filter_map(|w| {
        let (name, port) = w.rsplit_once(':')?;
        let port: u16 = port.parse().ok().filter(|p| *p > 0)?;
        (!name.is_empty()).then(|| (name.to_string(), port))
    }).fold(Vec::new(), |mut all: Vec<(String, u16)>, w| { // a name twice would be two rows with one key
        if !all.iter().any(|(n, _)| *n == w.0) { all.push(w) }
        all
    });
    if words.is_empty() { vec![("jump".into(), 5050), ("privoxy".into(), 8118)] } else { words }
}

/// The tab of each session: its window and name, by the ssh's pid. A pane is `pid\twindow\tindex name`.
fn tabs(t: &mut Tmux, session: &str, sessions: &[u32]) -> HashMap<u32, (String, String)> {
    if sessions.is_empty() {
        return HashMap::new();
    }
    let panes: HashMap<u32, (String, String)> = t.ask(&format!("list-panes -s -t {session} -F '#{{pane_pid}}\t#{{window_id}}\t#{{window_index}} #{{window_name}}'"))
        .iter().filter_map(|l| {
            let mut f = l.splitn(3, '\t');
            Some((f.next()?.parse().ok()?, (f.next()?.to_string(), clean(f.next()?))))
        }).collect();
    sessions.iter().filter_map(|&pid| {
        let own = std::iter::once(pid).chain(procs::ancestors(pid));
        own.filter_map(|p| panes.get(&p)).next().map(|tab| (pid, tab.clone()))
    }).collect()
}

/// The rows now; none if the hub was lost meanwhile (the caller keeps the rows it has and asks again).
pub fn run(t: &mut Tmux, session: &str, now: i64) -> Option<Vec<Row>> {
    let option = t.ask("display -p '|#{@tabrail_egress}'"); // always a bar: an unset option is one blank line, which the reply may drop
    let egress = egress(option.first()?.strip_prefix('|')?);
    let hosts = config::read();
    let procs = procs::scan(now, &egress.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>());
    let listening = net::listening();
    let held: HashMap<u32, Vec<u16>> = procs.iter().map(|p| (p.pid, net::held(p.pid, &listening))).collect();
    let sessions: Vec<u32> = procs.iter().filter(|p| p.name == "ssh" && !p.helper).map(|p| p.pid).collect();
    let tabs = tabs(t, session, &sessions);
    let (vpns, ports): (_, HashSet<u16>) = (net::vpns(), listening.values().copied().collect());
    Some(build(&In { hosts: &hosts, egress: &egress, procs: &procs, held: &held, listening: &ports, vpns: &vpns, tabs: &tabs }))
}

#[cfg(test)]
mod tests;
