//! What a frame knows of its view (draw/view.rs) for the wheel (turn/wheel.rs): where it stands, how far it may go, and the offset
//! the follow moved it to. The wheel's one rule is here, so that it clamps with the bounds `cut` clamped with.

/// Lines a wheel notch moves the list.
pub const NOTCH: usize = 3;

/// The view as drawn: `at` the list lines above it (the option clamped, or where the follow put it; turn/wheel.rs moves it to the
/// offset it writes, ahead of the redraw that shows it), `max` the last offset there is (0 where the list fits) and `moved` the
/// offset the follow moved it to, the one the option must be set to.
#[derive(Clone, Copy, Default)]
pub struct View {
    pub at: usize,
    pub max: usize,
    pub moved: Option<usize>,
}

impl View {
    /// The offset `notches` of the wheel lead to (down is positive, `NOTCH` lines each), none where the view stays: a list that
    /// fits, or the end in the notches' direction. Always from the offset as drawn, never the option's text: 500 at the end is the end.
    pub fn step(&self, notches: i32) -> Option<usize> {
        let to = (self.at as i64 + notches as i64 * NOTCH as i64).clamp(0, self.max as i64) as usize;
        (to != self.at).then_some(to)
    }
}
