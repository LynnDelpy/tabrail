//! A turn of the CI panel's loop (ci.rs): the run a key or a press asked to open, and the lines to draw.
use super::{open, runs::Run, screen, select::Select, source::Source, Panel};
use crate::control::Tmux;
use std::time::Duration;

impl Panel {
    /// The run Enter or a second press asked for, opened with the command `@tabrail_ci_ctl` names (read through the hub now).
    pub(super) fn opens(&mut self, t: &mut Tmux) {
        if let Some(run) = self.select.want.take() {
            if let Some(cmd) = open::ctl(t) { // none: the hub was lost, and the next press asks again
                self.select.open = Some(open::Open::new(run, cmd));
            }
        }
    }
}

/// How long the loop waits for an event: a read that runs is looked at more often than the times are counted.
pub(super) fn pause(select: &Select) -> Duration {
    Duration::from_millis(if select.open.as_ref().is_some_and(|o| o.reading()) { 200 } else { 1000 })
}

/// The `size` lines of the list, or of the open run (whose read this turn ends or starts).
pub(super) fn lines(select: &mut Select, source: &Source, rows: &[&Run], size: (usize, usize), now: i64) -> Vec<String> {
    match &mut select.open {
        Some(open) => {
            open.tick(rows, now);
            open.fit(size.1.saturating_sub(2));
            open::screen(open, size, now)
        }
        None => screen::screen(rows, (select.at, select.top, select.has), &source.note(now), size, now),
    }
}
