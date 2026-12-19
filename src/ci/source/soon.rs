//! The CI source's early refresh (source.rs): what a restart or a stop that has ended asks for.
use super::Source;

impl Source {
    /// A command of ours (a restart, a stop) has ended: the next refresh is now, and once more 5 s later (the CI is slow to show
    /// what was asked of it): two early ones in an interval at most.
    pub fn soon(&mut self, now: i64) {
        if self.early(now) {
            (self.next, self.again) = (self.next.min(now), now + 5);
        }
    }

    /// Whether an early refresh at `now` is within two in an interval; if so it is counted.
    pub(super) fn early(&mut self, now: i64) -> bool {
        let fresh = now - self.early[0] >= self.every;
        if fresh {
            self.early = [self.early[1], now];
        }
        fresh
    }
}
