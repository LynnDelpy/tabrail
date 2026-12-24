//! The wheel over the sidebar (input.rs: `Event::Wheel`, summed in `Tmux::notches`): the notches of a turn are one move of the list
//! (draw/view.rs, 3 lines a notch), written as the follow writes the option (frame.rs `scroll_to`). It acts on the frame on screen
//! and asks tmux for no frame: the write makes every sidebar redraw. Nothing while a tab or group is held (a drag) or a right press
//! waits for its menu (the rows its menu files name must stay the ones on screen), where the list fits, or past either end: no write.
use super::Loop;
use crate::control::Tmux;
use crate::frame::{self, Frame};

impl Loop<'_> {
    /// Scroll by the notches that came in, after the turn's clicks: a press in the same read starts a drag, and a drag has no wheel.
    pub(super) fn wheel(&mut self, t: &mut Tmux) {
        let held = self.drag.is_some() || self.menu_open.is_some();
        if let Some(to) = step(self.frame.as_mut(), held, std::mem::take(&mut t.notches)) {
            frame::scroll_to(t, to);
        }
    }
}

/// The offset the `notches` (down positive) lead to, where the write goes, none where there is nothing to write. The frame's view
/// is moved there too: a notch before the redraw this write brings must count from it, or two fast ones would write the same place.
fn step(frame: Option<&mut Frame>, held: bool, notches: i32) -> Option<usize> {
    let view = &mut frame.filter(|_| !held)?.screen.view;
    let to = view.step(notches)?;
    view.at = to;
    Some(to)
}

#[cfg(test)]
mod tests;
