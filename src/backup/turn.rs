//! A turn of the backup panel's loop (backup.rs): the keys and presses that came in, on the list or on the page Enter opened, and the lines to draw.
use super::{open::{self, Open}, screen};
use crate::control::Tmux;
use crate::grown;
use crate::input::go::{self, Dir};

impl super::Panel {
    /// What came in: Esc turned into the page's way back where the panel is not grown (before grown.rs strips every Esc), the keys and presses on the rows
    /// as last drawn (the open page's own while one is open, the keys behind its way back the list's), the page Enter asked for, a move of the keyboard asked for.
    pub(super) fn input(&mut self, t: &mut Tmux) {
        open::esc(&mut t.keys, self.open.is_some(), self.bar > 0);
        grown::leave(t, &self.pane, self.bar > 0);
        let (mut keys, mut clicks, table) = (std::mem::take(&mut t.keys), std::mem::take(&mut t.clicks), &self.source.table);
        let rows = table.view();
        if let Some(open) = &mut self.open {
            let items = table.items(&open.id);
            match open.input(keys, &items) {
                Some(behind) => { // back: the keys and presses behind it are the list's
                    (keys, self.select.has) = (behind, open.page.has);
                    self.open = None;
                }
                None => { // the page stays: its own
                    open.page.press(&std::mem::take(&mut clicks), &items, self.bar);
                    keys = Vec::new();
                }
            }
        }
        self.select.input(keys, &rows);
        self.select.press(&clicks, &rows, self.bar);
        if let Some(id) = self.select.want.take() {
            self.open = Some(Open::new(id, self.select.has));
        }
        let dir = self.toward();
        go::ask(t, &self.pane, dir);
    }

    /// The panel the keyboard is asked to move to, whichever of the list and the page took the arrow.
    fn toward(&mut self) -> Option<Dir> {
        let page = self.open.as_mut().and_then(|o| o.page.toward.take());
        self.select.toward.take().or(page)
    }

    /// The panel's `(width, height, grown)` lines: the page of the open backup (closed if a refresh took the backup away), else the list.
    pub(super) fn lines(&mut self, (width, height, big): (usize, usize, bool), now: i64) -> Vec<String> {
        let (bar, table) = (grown::bar(big, height), &self.source.table);
        let (rows, size, note) = (table.view(), (width, height - bar), self.source.note(now));
        self.bar = bar;
        self.select.follow(&rows, size.1.saturating_sub(2));
        let row = self.open.as_ref().and_then(|o| rows.iter().find(|r| r.id == o.id));
        let mut lines = match (&mut self.open, row) {
            (Some(open), Some(row)) => {
                let items = table.items(&open.id);
                open.page.follow(&items, size.1.saturating_sub(2));
                let sel = (open.page.at, open.page.top, open.page.has);
                open::screen(row, &items, sel, open.page.text.as_deref(), &note, size, now)
            }
            _ => {
                self.open = None;
                let sel = (self.select.at, self.select.top, self.select.has);
                screen::screen(&rows, sel, (&table.title(), self.select.text.as_deref()), &note, size, now)
            }
        };
        if bar == 1 {
            lines.insert(0, grown::top(width));
        }
        lines
    }
}
