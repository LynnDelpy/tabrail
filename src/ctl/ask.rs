//! The question a command waits behind (ctl.rs): `d` on a tunnel puts `stop NAME? y/n` on the last row, and `y` runs what it
//! was for. Any other key cancels it and is used for nothing else, the keyboard leaving does, and so does a move.
use super::{Ctl, Req};
use crate::input::keys::Key;

impl Ctl {
    /// Ask `question` (`y` runs `req`).
    pub fn ask(&mut self, question: String, req: Req) {
        (self.ask, self.note) = (Some((question, req)), String::new());
    }

    /// A key before the panel's own: with a question open it takes every key but the focus pair (the keyboard leaving cancels
    /// it); true if it did. Any other key takes the message off.
    pub fn take(&mut self, key: Key) -> bool {
        match (self.ask.take(), key) {
            (Some((_, req)), Key::Char('y')) => self.run(req),
            (Some(ask), Key::In) => self.ask = Some(ask),
            (Some(_), Key::Out) => return false,
            (Some(_), _) => {}
            (None, Key::In | Key::Out) => return false,
            (None, _) => {
                self.note.clear();
                return false;
            }
        }
        !matches!(key, Key::In | Key::Out)
    }

    /// Esc is the page's only on a grown page (grown.rs, which takes it out of the keys), and not then if a question is open or
    /// can open before it in this batch (a `d`): there it is a key like any other, `Char` of the ESC byte, and cancels the
    /// question in its place in the order.
    pub fn esc(&self, keys: &mut [Key], big: bool) {
        self.esc_for(keys, big, 'd');
    }

    /// The same for a panel whose question is opened by `opens` (the CI panel's `c`).
    pub fn esc_for(&self, keys: &mut [Key], big: bool, opens: char) {
        let mut asked = self.ask.is_some();
        for key in keys {
            asked |= *key == Key::Char(opens);
            if *key == Key::Esc && (asked || !big) {
                *key = Key::Char('\u{1b}');
            }
        }
    }
}
