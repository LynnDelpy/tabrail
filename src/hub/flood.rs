//! The flood guard of the hub's reader (watch.rs): a pane that sends more than 1 MiB a second for two seconds in a row is a flood, and the
//! reader switches its output off (`refresh-client -A %N:off`): tmux sends a control client every notification behind the output it has queued,
//! so a flood the hub drains at some 13 MB/s holds the sidebars' redraws back for as long as it runs (measured).
use std::time::Instant;

const HOT: usize = 1 << 20; // bytes a second

pub struct Flood {
    since: Instant, // the second being counted
    bytes: usize,
    hot: u8, // hot seconds in a row
}

impl Flood {
    pub fn new(now: Instant) -> Flood {
        Flood { since: now, bytes: 0, hot: 0 }
    }

    /// `n` more bytes from the pane. True when this makes the second hot second in a row.
    pub fn add(&mut self, n: usize, now: Instant) -> bool {
        self.bytes += n;
        let ms = now.duration_since(self.since).as_millis() as usize;
        if ms < 1000 {
            return false;
        }
        let hot = self.bytes * 1000 > HOT * ms;
        (self.since, self.bytes) = (now, 0);
        self.hot = if hot { self.hot + 1 } else { 0 };
        if self.hot < 2 {
            return false;
        }
        self.hot = 0;
        true
    }
}

#[cfg(test)]
mod tests;
