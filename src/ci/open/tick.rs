//! The open run's turn (open.rs): the list's run as of now, a read's end, and a new read when it is due.
use super::Open;
use crate::ci::{job::Out, runs::Run};

impl Open {
    /// The list's run as of now, the running read's end, and a new read when it is due.
    pub fn tick(&mut self, rows: &[&Run], now: i64) {
        match rows.iter().find(|r| r.id == self.id) {
            Some(run) => (self.run, self.gone) = ((*run).clone(), false),
            None if !self.gone => (self.gone, self.gone_at) = (true, now),
            None => {}
        }
        if self.was_live && !self.live() {
            self.feeds.iter_mut().for_each(|f| f.next = 0); // it ended: once more, at once
        }
        self.was_live = self.live();
        if let Some((job, over)) = &mut self.fetch {
            let (out, over) = (job.poll(), *over);
            if matches!(out, Out::Waiting) {
                return;
            }
            self.fetch = None;
            self.settle(out, over, now);
        }
        if self.due(now) {
            self.start(now);
        }
    }
}
