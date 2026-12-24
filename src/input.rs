//! Mouse input from the sidebar's terminal: tmux passes clicks on as SGR sequences
//! (ESC [ < button ; column ; row M) once main.rs has switched mouse reporting on, and the pointer's
//! moves while a button is held (button-event tracking: 32 for the left one, M only). A move or a
//! release carrying modifier bits (shift 4, meta 8, ctrl 16) counts all the same: tmux binds no
//! modified release key at all (it does bind modified drags, which tabrail-mouse.tmux marks), so a
//! modifier pressed mid-drag must neither freeze the ghost nor leave the drag held when the button
//! goes up. A modified press stays dropped, so a modified click still does nothing (drag.rs). The wheel is a report of its own
//! (button 64 up, 65 down), tmux passes it on to a pane that asked for the mouse as it does a click: it is `Event::Wheel`, never
//! a click that drag.rs would act on, and with a modifier held it is nothing (turn/wheel.rs scrolls the list on it).
use crate::control::Event;
use std::io::Read;
use std::sync::mpsc::Sender;

/// A mouse press, release or move with the left button held in the sidebar: which button, the column
/// and the row (both 1-based).
pub struct Click {
    pub right: bool,
    pub release: bool,
    pub motion: bool, // the left button held, the pointer on another cell: a drag's step
    pub col: usize,
    pub row: usize,
    pub with_in: bool, // a press that came with the panel's focus-in: the one that gave it the keyboard (control/focus.rs)
}

/// What one mouse report says, `params` the text after `[<` (button;column;row) and `press` for a final M,
/// not m: a left or right press or release, or a move with the left button held; none for anything else.
pub fn click(params: &str, press: bool) -> Option<Click> {
    let n: Vec<usize> = params.split(';').filter_map(|s| s.parse().ok()).collect();
    let raw = *n.first().unwrap_or(&usize::MAX);
    let b = raw & !(4 | 8 | 16); // shift, meta or ctrl held: a move and a release count anyway
    if n.len() == 3 && if b == 32 { press } else { (b == 0 || b == 2) && (!press || raw == b) } {
        return Some(Click { right: b == 2, release: !press, motion: b == 32, col: n[1], row: n[2], with_in: false });
    }
    None
}

/// A wheel notch, `params` and `press` as for `click`: true for up (button 64), false for down (65). tmux sends no release for it,
/// and with shift, meta or ctrl held (bits 4, 8, 16: 68, 69, 72, 80 …) a notch is none of the sidebar's, nor are the tilts 66 and 67.
pub fn wheel(params: &str, press: bool) -> Option<bool> {
    let n: Vec<usize> = params.split(';').filter_map(|s| s.parse().ok()).collect();
    (press && n.len() == 3 && (n[0] == 64 || n[0] == 65)).then(|| n[0] == 64)
}

/// What one mouse report is to the sidebar: a click, or a wheel notch.
pub fn report(params: &str, press: bool) -> Option<Event> {
    click(params, press).map(Event::Click).or(wheel(params, press).map(Event::Wheel))
}

/// Presses and releases of the left (button 0) and right (button 2) button and moves with the left one
/// held (button 32) become Event::Click, the wheel Event::Wheel.
pub fn read_clicks(tx: Sender<Event>) {
    let (mut buf, mut chunk) = (Vec::new(), [0u8; 256]);
    while let Ok(n @ 1..) = std::io::stdin().read(&mut chunk) {
        buf.extend_from_slice(&chunk[..n]);
        while let Some(end) = buf.iter().position(|&b| b == b'M' || b == b'm') {
            let (seq, press) = (String::from_utf8_lossy(&buf[..end]).to_string(), buf[end] == b'M');
            buf.drain(..=end);
            if report(seq.rsplit("[<").next().unwrap_or(""), press).is_some_and(|event| tx.send(event).is_err()) {
                return;
            }
        }
    }
}

pub mod go;
pub mod keys;
mod pump;

#[cfg(test)]
mod tests;
