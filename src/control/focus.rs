//! Which press gave a dashboard panel the keyboard (control.rs). tmux's binding runs `select-pane`, whose hook sends the panel
//! ESC [ I, and then passes the press on, so the two arrive one behind the other; a read may split them, and the panel's turn may
//! take one in a later turn than the other. The order they came in in says which press it was, never the time the panel gets
//! to them: the press marks `with_in`, a press that follows a focus-in just before it, or a focus-in that follows a press still
//! waiting in `clicks`; the next press after that is a press like another (a fast second click opens).
use crate::input::Click;
use std::time::{Duration, Instant};

const NEAR: Duration = Duration::from_millis(300); // between a focus-in and the press it came with

#[derive(Default)]
pub struct Focus {
    gained: Option<Instant>,           // a focus-in no press has taken yet
    pressed: Option<(usize, Instant)>, // the last left press: its place in `clicks`, and when
}

impl Focus {
    /// A press came in, to be `clicks[at]`.
    pub fn press(&mut self, click: &mut Click, at: usize) {
        if click.right || click.release || click.motion {
            return;
        }
        click.with_in = self.gained.take().is_some_and(|t| t.elapsed() < NEAR);
        self.pressed = Some((at, Instant::now()));
    }

    /// The panel gained the keyboard: the press just before it, still in `clicks`, came with it, else the next one will.
    pub fn gained(&mut self, clicks: &mut [Click]) {
        match self.pressed.take().filter(|(at, t)| t.elapsed() < NEAR && *at < clicks.len()) {
            Some((at, _)) => clicks[at].with_in = true,
            None => self.gained = Some(Instant::now()),
        }
    }
}

#[cfg(test)]
mod tests;
