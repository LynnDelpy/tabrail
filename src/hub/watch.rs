//! What the hub's reader (out.rs) keeps of each pane: its scanner (osc.rs), its flood guard (flood.rs) and what it last set as the pane's
//! `@progress`, and the tmux commands a line of output leads to. A flood is switched off, and on again when its window has been quiet for a
//! second (asked of tmux itself, by `window_activity`: a switched-off pane is silent, so the hub cannot see it), or after a minute: on again
//! while it still floods costs the sidebars a stall each time (measured: 0.6 to 0.9 s).
use super::pane::Pane;
use std::{collections::HashMap, time::{Duration, Instant}};

const BACKLOG: Duration = Duration::from_secs(3); // what tmux had queued for a pane still arrives after its `off`: no sign that it is on
const GIVE_UP: u32 = 60; // quiet checks, a second apart, before the pane is switched on whatever it does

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

#[derive(Default)]
pub struct Watch {
    panes: HashMap<String, Pane>,
    times: u64, // panes switched off so far
}

impl Watch {
    /// One `%output` line of `pane` (`%12`), `epoch` the time now in seconds: the commands and waits it leads to.
    pub fn line(&mut self, pane: &[u8], data: &[u8], now: Instant, epoch: u64) -> Vec<Act> {
        let Some(id) = std::str::from_utf8(pane).ok().filter(|p| is_pane(p)) else { return vec![] };
        let Watch { panes, times } = self;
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
            acts.push(Act::Cmd(format!("refresh-client -A '{id}:off'")));
            acts.push(Act::After(Duration::from_secs(1), Wait::Check(id.to_string(), *times, 1)));
        }
        acts
    }

    /// A pause is over.
    pub fn wait(&mut self, w: Wait, now: Instant, epoch: u64) -> Vec<Act> {
        match w {
            Wait::Set(id) => {
                let Some(p) = self.panes.get_mut(&id) else { return vec![] };
                p.waiting = false;
                let Some(r) = p.hold.take() else { return vec![] };
                let mut acts: Vec<Act> = p.apply(&id, r, now, epoch).map(Act::Cmd).into_iter().collect();
                if p.hold.is_some() {
                    // another report went out meanwhile, and this one is too soon after it: wait out the rest, or the last report of a burst is lost
                    p.waiting = true;
                    acts.push(Act::After(p.rest(now), Wait::Set(id)));
                }
                acts
            }
            Wait::Check(id, time, n) => {
                if !self.off_since(&id, time) {
                    return vec![]; // it came on by itself, or went off again since
                }
                let on = format!("refresh-client -A '{id}:on'");
                if n >= GIVE_UP {
                    return vec![Act::Cmd(on)];
                }
                let quiet_before = epoch.saturating_sub(1);
                vec![
                    Act::Cmd(format!("if -F -t '{id}' '#{{e|<:#{{window_activity}},{quiet_before}}}' \"{on}\"")),
                    Act::After(Duration::from_secs(1), Wait::Check(id, time, n + 1)),
                ]
            }
        }
    }

    /// A wait that could not be started (no thread for it): its state is put right, and a pane that is off is switched on at once.
    pub fn abandon(&mut self, w: Wait) -> Vec<Act> {
        match w {
            Wait::Set(id) => {
                self.panes.get_mut(&id).iter_mut().for_each(|p| p.waiting = false);
                vec![]
            }
            Wait::Check(id, time, _) if self.off_since(&id, time) => vec![Act::Cmd(format!("refresh-client -A '{id}:on'"))],
            Wait::Check(..) => vec![],
        }
    }

    fn off_since(&self, id: &str, time: u64) -> bool {
        self.panes.get(id).is_some_and(|p| p.off.map(|(t, _)| t) == Some(time))
    }
}

fn is_pane(s: &str) -> bool {
    s.strip_prefix('%').is_some_and(|n| !n.is_empty() && n.len() < 10 && n.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod floods;
#[cfg(test)]
mod tests;
