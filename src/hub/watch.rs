//! What the hub's reader (out.rs) keeps of each pane: its scanner (osc.rs), its flood guard (flood.rs) and what it last set as the pane's
//! `@progress`, and the tmux commands a line of output leads to. A flood is paused (never turned `off`: tmux stops reading a pane every client
//! turned off, and with no terminal attached the hub is the only one, so the program would block), and continued when its window has been quiet for a
//! second (asked of tmux itself, by `window_activity`: a paused pane sends the hub nothing), or after a minute, twice as long for each time it is
//! flooding again within seconds of that (pane.rs): continued while it still floods it costs the sidebars a stall each time.
use super::pane::{Pane, BASE};
use std::{collections::HashMap, time::{Duration, Instant}};

const BACKLOG: Duration = Duration::from_secs(3); // what tmux had already written still arrives after the pause: no sign that it is on

/// What out.rs does after a pause.
#[derive(Clone)]
pub enum Wait {
    Set(String),
    Check(String, u64, u32), // the pane, which time it was switched off, how many checks so far
}

pub enum Act {
    Cmd(String),
    After(Duration, Wait),
}

pub struct Watch {
    panes: HashMap<String, Pane>,
    times: u64, // panes switched off so far
    base: u32,  // the quiet checks of a first flood (`TABRAIL_FLOOD_WAIT`, for a test: seconds, 2 to 60)
}

impl Default for Watch {
    fn default() -> Watch {
        Watch { panes: HashMap::new(), times: 0, base: BASE }
    }
}

impl Watch {
    /// A Watch with the first wait of `TABRAIL_FLOOD_WAIT` (seconds, 2 to 60: for a test that cannot wait a minute), else 60.
    pub fn from_env(v: Option<&str>) -> Watch {
        Watch { base: v.and_then(|s| s.parse().ok()).filter(|n| (2..=BASE).contains(n)).unwrap_or(BASE), ..Watch::default() }
    }

    /// One `%output` line of `pane` (`%12`), `epoch` the time now in seconds: the commands and waits it leads to.
    pub fn line(&mut self, pane: &[u8], data: &[u8], now: Instant, epoch: u64) -> Vec<Act> {
        let Some(id) = std::str::from_utf8(pane).ok().filter(|p| is_pane(p)) else { return vec![] };
        let Watch { panes, times, base } = self;
        if !panes.contains_key(id) {
            if panes.len() > 2000 {
                panes.retain(|_, p| p.off.is_some() || p.hold.is_some() || p.waiting); // closed panes leave their entry
            }
            panes.insert(id.to_string(), Pane::new(now));
        }
        let Some(p) = panes.get_mut(id) else { return vec![] };
        if p.off.is_some_and(|(_, at)| now.duration_since(at) > BACKLOG) {
            (p.off, p.scan) = (None, Default::default()); // output long after the off: it is on, from a sequence's start
        }
        let (mut got, mut acts) = (vec![], vec![]);
        p.scan.feed(data, |r| got.push(r));
        for r in got {
            match p.apply(id, r, now, epoch) {
                Some(cmd) => acts.push(Act::Cmd(cmd)),
                None if p.hold.is_some() && !p.waiting => {
                    p.waiting = true;
                    acts.push(Act::After(p.rest(now), Wait::Set(id.to_string())));
                }
                None => {}
            }
        }
        if p.flood.add(data.len(), now) {
            *times += 1;
            p.off = Some((*times, now));
            p.tripped(now, *base);
            acts.push(Act::Cmd(format!("refresh-client -A '{id}:pause'")));
            acts.push(Act::After(Duration::from_secs(1), Wait::Check(id.to_string(), *times, 1)));
        }
        acts
    }
}

fn is_pane(s: &str) -> bool {
    s.strip_prefix('%').is_some_and(|n| !n.is_empty() && n.len() < 10 && n.bytes().all(|b| b.is_ascii_digit()))
}

mod waits;
#[cfg(test)]
mod floods;
#[cfg(test)]
mod tests;
