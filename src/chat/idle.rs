//! When the chat lets its claude go: after TABRAIL_CHAT_IDLE seconds in which no turn ran and no key
//! was typed (default 600; 0 never lets it go). The live reader's Haiku had held 141 MiB since
//! 2026-11-24 for questions that come rarely (spec-memory CAP-3). Nothing is shown for it and the
//! conversation stays, so the next question resumes it (session.rs), and the first key after that
//! starts claude again, so its start-up overlaps the typing rather than following it.
use std::env;
use std::time::{Duration, Instant};

pub struct Idle {
    limit: Option<Duration>, // None: never let it go
    last: Instant,           // the last key, or the end of the last turn
    stopped: bool,           // let go for being idle, which a key undoes; a crash is not this
}

impl Idle {
    pub fn new() -> Idle {
        let secs: u64 = env::var("TABRAIL_CHAT_IDLE").ok().and_then(|v| v.parse().ok()).unwrap_or(600);
        Idle { limit: (secs > 0).then(|| Duration::from_secs(secs)), last: Instant::now(), stopped: false }
    }

    /// A turn ended: the limit counts from here.
    pub fn active(&mut self) {
        self.last = Instant::now();
    }

    /// claude is running again: nothing is owed to a key, and the limit counts from here.
    pub fn started(&mut self) {
        (self.last, self.stopped) = (Instant::now(), false);
    }

    /// Whether claude should be let go now. A running turn is never cut, however long it takes, and
    /// the limit counts from its end.
    pub fn over(&mut self, turn: bool) -> bool {
        if turn {
            self.active();
        }
        let over = !turn && !self.stopped && self.limit.is_some_and(|l| self.last.elapsed() >= l);
        self.stopped |= over;
        over
    }

    /// A key arrived: the limit counts from here, and whether claude has to be started again for it.
    pub fn woke(&mut self) -> bool {
        self.last = Instant::now();
        self.stopped
    }
}

#[cfg(test)]
mod tests;
