//! One pane of the hub's reader (watch.rs): its scanner (osc.rs), its flood guard (flood.rs) and what it last set as its `@progress`
//! (`STATE;PERCENT;EPOCH`, as `tabrail-progress` sets it: the sidebars read it alike).
use super::{flood::Flood, osc::{Report, Scan}};
use std::time::{Duration, Instant};

pub const EVERY: Duration = Duration::from_millis(500); // the option is set at most twice a second
pub const BEAT: Duration = Duration::from_secs(60); // an unchanged report is set again after a minute: the sidebar ends one that is 5 minutes old
pub const BASE: u32 = 60; // quiet checks, a second apart, before a flooding pane is switched on whatever it does
const AGAIN: Duration = Duration::from_secs(10); // a flood that is back this soon after that is the same flood
const CAP: u32 = 300; // 5 min: a window that keeps writing passes no quiet check, so this long a pane can stay unread after a flood

pub struct Pane {
    pub scan: Scan,
    pub flood: Flood,
    pub hold: Option<Report>,              // a report that came too soon after the last command
    pub waiting: bool,                     // a Wait::Set is on its way
    pub off: Option<(u64, Instant)>,       // switched off (the number of this time, and when), until output a while later shows it is on again
    pub wait: u32,                         // the quiet checks of this time before the fallback switches it on
    fallback: Option<Instant>,             // when the fallback last switched it on
    pct: u8,                               // the percent the program last reported, set or not: a report without one keeps it
    set: Option<(u8, u8, Instant)>,        // what the option holds: state, percent, since when (none: nothing set)
    last: Instant,                         // the last command for the option
    sure: bool,                            // the hub has set or unset it itself: before that it cannot know that nothing is set
}

impl Pane {
    pub fn new(now: Instant) -> Pane {
        let last = now.checked_sub(EVERY).unwrap_or(now);
        Pane { scan: Scan::default(), flood: Flood::new(now), hold: None, waiting: false, off: None, wait: BASE, fallback: None, pct: 0, set: None, last, sure: false }
    }

    /// The guard tripped: the quiet checks before the fallback. A pane that is flooding again within AGAIN of the fallback waits twice as long as
    /// it did (up to CAP), any other pane `base`. A fallback counts for the first flood after it only (a quiet check can switch the pane on in between,
    /// unseen), and nothing of it outlives a quiet spell, so a pane id that comes back starts from `base`.
    pub fn tripped(&mut self, now: Instant, base: u32) {
        self.wait = match self.fallback.take() {
            Some(at) if now.duration_since(at) < AGAIN => self.wait.saturating_mul(2).min(CAP),
            _ => base,
        };
    }

    /// The fallback switched it on.
    pub fn fell_back(&mut self, now: Instant) {
        self.fallback = Some(now);
    }

    /// How long until a report may go out again.
    pub fn rest(&self, now: Instant) -> Duration {
        EVERY.saturating_sub(now.duration_since(self.last)).max(Duration::from_millis(10))
    }

    /// The command for a report: none when the option holds it already, or when it came too soon (it is kept, and the last one is set later).
    /// A pane whose command is `claude` is left alone, set and clear (it reports its own state): tmux asks that, as the command runs.
    pub fn apply(&mut self, id: &str, r: Report, now: Instant, epoch: u64) -> Option<String> {
        self.pct = if r.state == 0 { 0 } else { r.percent.unwrap_or(self.pct) };
        let pct = self.pct;
        let same = match self.set {
            Some((s, p, at)) => r.state != 0 && (s, p) == (r.state, pct) && now.duration_since(at) < BEAT,
            None => r.state == 0 && self.sure,
        };
        if same {
            self.hold = None;
            return None;
        }
        if now.duration_since(self.last) < EVERY {
            self.hold = Some(r);
            return None;
        }
        (self.hold, self.last, self.sure) = (None, now, true);
        let cmd = if r.state == 0 {
            self.set = None;
            format!("set -pu -t '{id}' @progress")
        } else {
            self.set = Some((r.state, pct, now));
            format!("set -p -t '{id}' @progress '{};{pct};{epoch}'", r.state)
        };
        Some(format!("if -F -t '{id}' '#{{!=:#{{pane_current_command}},claude}}' \"{cmd}\""))
    }
}
