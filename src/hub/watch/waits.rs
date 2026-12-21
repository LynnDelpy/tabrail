//! What the reader (out.rs) does when a pause is over (watch.rs): a held report is set, or a paused pane is asked after, and continued.
use super::*;

impl Watch {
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
                let Some(p) = self.panes.get_mut(&id).filter(|p| p.off.map(|(t, _)| t) == Some(time)) else {
                    return vec![]; // it came on by itself, or went off again since
                };
                let resume = format!("refresh-client -A '{id}:continue'"); // `on` would not lift a pause
                if n >= p.wait {
                    p.fell_back(now);
                    return vec![Act::Cmd(resume)];
                }
                let quiet_before = epoch.saturating_sub(1);
                vec![
                    Act::Cmd(format!("if -F -t '{id}' '#{{e|<:#{{window_activity}},{quiet_before}}}' \"{resume}\"")),
                    Act::After(Duration::from_secs(1), Wait::Check(id, time, n + 1)),
                ]
            }
        }
    }

    /// A wait that could not be started (no thread for it): its state is put right, and a paused pane is continued at once.
    pub fn abandon(&mut self, w: Wait) -> Vec<Act> {
        match w {
            Wait::Set(id) => {
                self.panes.get_mut(&id).iter_mut().for_each(|p| p.waiting = false);
                vec![]
            }
            Wait::Check(id, time, _) if self.off_since(&id, time) => vec![Act::Cmd(format!("refresh-client -A '{id}:continue'"))],
            Wait::Check(..) => vec![],
        }
    }

    fn off_since(&self, id: &str, time: u64) -> bool {
        self.panes.get(id).is_some_and(|p| p.off.map(|(t, _)| t) == Some(time))
    }
}
