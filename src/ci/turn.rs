//! A turn of the CI panel's loop (ci.rs): the keys and presses that came in, the run one asked to open, and the lines to draw.
use super::{open, runs::Run, screen::{self, Note}, select::Select, source::Source, Panel};
use crate::control::Tmux;
use crate::input::{go, keys::Key};
use crate::grown;
use std::time::Duration;

impl Panel {
    /// What came in: Esc turned into the run's or the question's key where it is not the page's, the page's own Esc and back mark,
    /// the keys and presses on the rows as last drawn (`@tabrail_ci_ctl` read first if a key runs it), a move of the keyboard
    /// asked for, and a refresh of the list at once when a restart or a stop has ended.
    pub(super) fn input(&mut self, t: &mut Tmux, now: i64) {
        self.select.esc(&mut t.keys, self.bar > 0);
        grown::leave(t, &self.pane, self.bar > 0);
        self.select.cmd = t.keys.iter().any(|k| matches!(k, Key::Char('r' | 'c'))).then(|| open::ctl(t)).flatten();
        self.select.esc(&mut t.keys, self.bar > 0); // what came in during those asks too
        let rows = self.source.table.view(now);
        self.select.input(std::mem::take(&mut t.keys), &rows);
        self.select.press(&std::mem::take(&mut t.clicks), &rows, self.bar);
        self.opens(t);
        go::ask(t, &self.pane, self.select.toward.take());
        if std::mem::take(&mut self.select.ctl.ended) {
            self.source.soon(now);
        }
    }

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
    Duration::from_millis(if select.ctl.running() || select.open.as_ref().is_some_and(|o| o.reading()) { 200 } else { 1000 })
}

/// The `size` lines of the list, or of the open run (whose read this turn ends or starts).
pub(super) fn lines(select: &mut Select, source: &Source, rows: &[&Run], size: (usize, usize), now: i64) -> Vec<String> {
    let say = select.ctl.line();
    match &mut select.open {
        Some(open) => {
            open.msg = say;
            open.tick(rows, now);
            open.fit(size.1.saturating_sub(2));
            open::screen(open, size, now)
        }
        None => screen::screen(rows, (select.at, select.top, select.has), &say.map_or_else(|| source.note(now), Note::Say), size, now),
    }
}
