//! One pane of the hub's reader (watch.rs): its scanner (osc.rs), its flood guard (flood.rs) and what it last set as its `@progress`
//! (`STATE;PERCENT;EPOCH`, as `tabrail-progress` sets it: the sidebars read it alike).
use super::{flood::Flood, osc::{Report, Scan}};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const EVERY: Duration = Duration::from_millis(500); // the option is set at most twice a second
const BEAT: Duration = Duration::from_secs(60); // an unchanged report is set again after a minute: the sidebar ends one that is 5 minutes old

pub struct Pane {
    pub scan: Scan,
    pub flood: Flood,
    pct: u8,                          // the last percent: a report without one keeps it
    set: Option<(u8, u8, Instant)>,   // what the option holds: state, percent, since when (none: nothing set)
    last: Instant,                    // the last command for the option
    pub hold: Option<Report>,             // a report that came too soon after it
    pub waiting: bool,                    // a Wait::Set is on its way
    pub off: Option<(u64, Instant)>,      // switched off (the number of this time, and when), until output a while later shows it is on again
}

impl Pane {
    pub fn new(now: Instant) -> Pane {
        Pane { scan: Scan::default(), flood: Flood::new(now), pct: 0, set: None, last: now.checked_sub(EVERY).unwrap_or(now), hold: None, waiting: false, off: None }
    }

    /// The command for a report: none when the option holds it already, or when it came too soon (it is kept, and the last one is set later).
    /// A pane whose command is `claude` is left alone (it reports its own state): tmux asks that, as the command runs.
    pub fn apply(&mut self, id: &str, r: Report, now: Instant) -> Option<String> {
        let pct = r.percent.unwrap_or(self.pct);
        let same = match self.set {
            Some((s, p, at)) => r.state != 0 && (s, p) == (r.state, pct) && now.duration_since(at) < BEAT,
            None => r.state == 0,
        };
        if same {
            self.hold = None;
            return None;
        }
        if now.duration_since(self.last) < EVERY {
            self.hold = Some(r);
            return None;
        }
        (self.hold, self.last) = (None, now);
        if r.state == 0 {
            self.set = None;
            return Some(format!("set -pu -t '{id}' @progress"));
        }
        (self.set, self.pct) = (Some((r.state, pct, now)), pct);
        let epoch = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Some(format!("if -F -t '{id}' '#{{!=:#{{pane_current_command}},claude}}' \"set -p -t '{id}' @progress '{};{pct};{epoch}'\"", r.state))
    }
}

