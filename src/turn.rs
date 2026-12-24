//! One turn of the sidebar's loop (main.rs): wait for tmux or the mouse, ask tmux for a frame
//! (frame.rs) and draw it, act on the clicks. Moves with the left button held take a path of their
//! own: the drag's ghost (ghost.rs) drawn from the last frame, no tmux command; while a ghost shows,
//! not even the clock's tick. A left release acts on the frame last drawn, the one it was let go on;
//! clicks after it wait for the frame asked next, as the drop moved the rows a press is read from. A
//! drag ends with no ghost and nothing on its release once a frame reads anything but `1` in the drag
//! mark (tabrail-mouse.tmux), its tab is hidden, or the dragged tab's own row has left the frame.
use crate::control::Tmux;
use crate::frame::{Frame, Source};
use crate::shown::{Shown, Wake};
use crate::{draw, drag::{self, Drag}, ghost};
use std::{io::Write, time::{Duration, Instant}};

mod wheel;

pub struct Loop<'a> {
    pub source: Source<'a>,
    pub view: Shown,
    pub frame: Option<Frame>,
    pub drag: Option<Drag>,    // a left press until its release
    pub shown: Vec<String>,    // the lines on screen
    pub drawn: (usize, usize), // and their size
    pub ghost: bool,           // a dragged tab's ghost is on screen
    // drawing is paused from a right press until the next change or click after the menu's first
    // moment, 10 s at most: it would paint over the right-click menu tmux shows there
    pub menu_open: Option<Instant>,
}

impl Loop<'_> {
    pub fn turn(&mut self, t: &mut Tmux) {
        let calm = t.notes.is_empty() && !(t.clicks.is_empty() && t.notches == 0); // clicks or notches at entry, nothing from tmux
        let (before, wake) = (self.view.is(), self.view.wait(t));
        // hidden now, or when the notes were followed for pending clicks (one that seemed hidden and
        // is clicked is shown after all): no menu, no drag left, and every line repainted
        let shown = wake == Wake::Shown && (self.view.is() || !before);
        if !shown { (self.menu_open, self.drawn, self.drag, t.notches) = (None, (0, 0), None, 0); } // a notch of a hidden tab is none
        let last = shown && self.frame.is_some(); // the frame last drawn is still on screen
        let mut moved = calm; // a turn of moves alone: the ghost from that frame, tmux asked nothing
        if let Some(at) = last.then(|| t.clicks.iter().position(|c| c.release && !c.right)).flatten() {
            let mut rest = t.clicks.split_off(at + 1); // the clicks after it: for the frame asked next
            self.clicks(t); // up to the release, on the frame last drawn, the one it was let go on
            rest.append(&mut t.clicks); // what came in while the drop ran goes after them
            (t.clicks, moved) = (rest, false); // a press after it reads rows the drop has moved
        }
        if !(moved && last && t.clicks.iter().all(|c| c.motion)) {
            let Some(frame) = self.source.ask(t, wake) else { return }; // the new width next turn; hidden: none
            self.drag = self.drag.take().filter(|d| frame.held && !ghost::gone(&frame, d)); // ended
            self.frame = Some(frame);
        }
        self.draw();
        if !self.clicks(t) {
            self.draw(); // the ghost moved or went; a command's own change redraws when tmux reports it
        }
        self.wheel(t);
        let woke = t.wait((!self.ghost).then_some(Duration::from_secs(1)));
        let age = self.menu_open.map_or(Duration::ZERO, |since| since.elapsed());
        if (woke && age > Duration::from_millis(500)) || age > Duration::from_secs(10) {
            self.menu_open = None; // None leaves age zero: it stays closed
        }
    }

    /// Act on the clicks waiting, on the last frame; true if a command went to tmux.
    fn clicks(&mut self, t: &mut Tmux) -> bool {
        let (Some(f), mut sent) = (&self.frame, false) else { return false };
        for click in std::mem::take(&mut t.clicks) {
            if click.right && !click.release {
                // tmux's right press moved the keyboard here: give it back; its menu opens on release
                t.ask(&format!("last-pane -t {}", self.source.pane));
                (self.menu_open, sent) = (Some(Instant::now()), true);
            } else if !click.right {
                if let Some(d) = self.drag.as_mut().filter(|_| click.motion || click.release) {
                    d.to(click.row, click.col);
                    if click.release {
                        ghost::place(f, d); // where it lands: the spot at the release's row
                    }
                }
                let (row, p) = (f.screen.rows.get(click.row), &self.source.place);
                for cmd in drag::left(&click, row, &f.tabs, &f.groups, &f.folded, p, &mut self.drag) {
                    t.ask(&cmd);
                    sent = true;
                }
            }
        }
        sent
    }

    /// The frame, with the ghost while a tab is dragged off its row: only the lines that changed.
    fn draw(&mut self) {
        self.ghost = false;
        let (Some(f), None) = (&self.frame, self.menu_open) else { return };
        let ghost = self.drag.as_mut().and_then(|d| ghost::screen(f, d));
        self.ghost = ghost.is_some();
        let lines = ghost.map_or_else(|| f.screen.lines.clone(), |(lines, _)| lines);
        if self.drawn != f.size {
            (self.shown, self.drawn) = (Vec::new(), f.size); // tmux reflowed the old lines: repaint them all
        }
        let mut out = std::io::stdout();
        let _ = out.write_all(draw::changes(&mut self.shown, lines).as_bytes()).and_then(|_| out.flush());
    }
}
