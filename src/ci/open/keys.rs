//! The open run's keys and scrolling (open.rs): `j` and `k` (and the arrows) scroll the stages or the log, `l` goes between them,
//! Esc or `←` goes back: from the log to the stages, from the stages to the list.
use super::Open;
use crate::input::keys::Key;

/// The Esc that a panel that is not grown is sent as a key of its own (grown.rs takes the other one).
pub const ESC: Key = Key::Char('\u{1b}');

impl Open {
    /// Where the view is in what it can scroll, for the arrows (go.rs): its position from the top and the length of the way.
    pub fn span(&self) -> (usize, usize) {
        let max = self.most();
        (if self.log { max.saturating_sub(self.back) } else { self.top.min(max) }, max + 1)
    }

    fn most(&self) -> usize {
        (if self.log { self.text.len() } else { self.stages.len() }).saturating_sub(self.body)
    }

    /// `body` rows for the stages or the log's lines: no scroll goes past what there is.
    pub fn fit(&mut self, body: usize) {
        self.body = body;
        let max = self.most();
        (self.top, self.back) = (self.top.min(if self.log { 0 } else { max }), self.back.min(if self.log { max } else { 0 }));
    }

    /// A key; false once the run is to be closed (back to the list).
    pub fn key(&mut self, key: Key) -> bool {
        match key {
            Key::Up if self.log => self.back += 1,
            Key::Down if self.log => self.back = self.back.saturating_sub(1),
            Key::Up => self.top = self.top.saturating_sub(1),
            Key::Down => self.top += 1,
            Key::Char('l') => self.view(!self.log),
            Key::Char('\u{1b}') if self.log => self.view(false),
            Key::Char('\u{1b}') => return false,
            _ => {}
        }
        true
    }

    /// The other view: what runs for this one is killed, and the other's read is due at once.
    fn view(&mut self, log: bool) {
        (self.log, self.fetch, self.back) = (log, None, 0);
        self.feeds[usize::from(log)].next = 0;
    }
}

#[cfg(test)]
mod tests;
