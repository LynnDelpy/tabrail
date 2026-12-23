//! A turn of the backup panel's loop (backup.rs): the keys and presses that came in, on the list or on the page Enter opened, and the lines to draw.
use super::{open::{self, Open}, screen};
use crate::control::Tmux;
use crate::grown;
use crate::input::{go::{self, Dir}, keys::Key, Click};

impl super::Panel {
    /// What came in: Esc turned into the page's way back where the panel is not grown (before grown.rs strips every Esc), the keys and presses
    /// (`route`), a move of the keyboard asked for.
    pub(super) fn input(&mut self, t: &mut Tmux) {
        open::esc(&mut t.keys, self.open.is_some(), self.bar > 0);
        grown::leave(t, &self.pane, self.bar > 0);
        self.route(std::mem::take(&mut t.keys), std::mem::take(&mut t.clicks));
        let dir = self.toward();
        go::ask(t, &self.pane, dir);
    }

    /// The keys and presses on the rows as last drawn: the open page's own while one is open, up to its way back, and then (the presses of that turn
    /// are dropped: they came in no order with the key, and may be aimed at the page's rows) the keys behind it the list's; the page Enter asked for is opened.
    fn route(&mut self, mut keys: Vec<Key>, mut clicks: Vec<Click>) {
        let table = &self.source.table;
        let rows = table.view();
        if let Some(open) = &mut self.open {
            let items = table.items(&open.id);
            match open.input(keys, &items) {
                Some(behind) => { // back: the page's asked move of the keyboard and its focus are the list's now
                    (keys, clicks, self.select.has) = (behind, Vec::new(), open.page.has);
                    self.select.toward = self.select.toward.or(open.page.toward.take());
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
                if let Some(open) = self.open.take() { // its backup is gone: the list takes the keyboard's state the page kept
                    self.select.has = open.page.has;
                }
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

#[cfg(test)]
mod tests;
#[cfg(test)]
mod lines;
