//! The dashboard's agents panel, `tabrail --agents` (tabrail-dash runs it in the dashboard's first pane): a
//! row for each Claude Code tab of the session, the sidebar's own state text, then group and topic, in
//! Alt+0's order (rows.rs). `j` and `k` or the arrows move the selection, Enter or a click on a row shows
//! its tab. `❯` marks the selection only while the panel holds the keyboard, which tabrail-dash.tmux tells it
//! (ESC [ I and ESC [ O, input/keys.rs). It reaches tmux through its session's hub as a sidebar does (no
//! control client of its own), and while its tab is hidden (shown.rs) draws and asks nothing. Not a sidebar: it
//! sets no @sidebar and starts no sleep named as this binary, which a restore would bring back as a second one. Grown
//! (grown.rs) it has the whole page, its top row the back mark.
mod rows;
mod select;

use crate::control::Tmux;
use crate::grown;
use crate::input::{go, keys};
use crate::shown::{Shown, Wake};
use crate::{draw, look, model, record, settings};
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, thread};

struct Panel {
    view: Shown,
    pane: String,
    bar: usize,             // the rows the back mark takes: 1 while the page is its own (as last asked)
    list: String,           // the command for the tabs
    rows: Vec<rows::Entry>, // the rows as last drawn
    select: select::Select,
    shown: Vec<String>,     // the lines on screen
    drawn: (usize, usize),  // and their size
}

pub fn run() {
    let pane = env::var("TMUX_PANE").expect("runs inside a tmux pane");
    let ids = Command::new("tmux").args(["display", "-p", "-t", &pane, "#{session_id} #{pid} #{window_id} #{pane_active}"])
        .output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let ids: Vec<&str> = ids.split(' ').chain(["", "0", "", ""]).collect();
    // a terminal that reads whole keys (AGENTS.md); the alternate screen, which keeps no history, the cursor
    // hidden, no wrapping, and the mouse: presses and releases only, the panel has no drag
    let _ = Command::new("stty").args(["-icanon", "-echo", "-isig", "-ixon", "icrnl"]).stdin(Stdio::inherit()).status();
    let mut out = std::io::stdout();
    let _ = write!(out, "\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1000h\x1b[?1006h").and_then(|_| out.flush());
    let mut t = Tmux::attach(ids[1], ids[0], &pane, ids[2]).expect("the hub of tmux's control connection");
    let tx = t.tx.clone();
    thread::spawn(move || keys::read(tx));
    let mut panel = Panel { view: Shown::new(ids[0], ids[2]), list: model::list(ids[0]), pane, bar: 0, rows: Vec::new(),
                            select: select::Select::new(ids[3] == "1"), shown: Vec::new(), drawn: (0, 0) };
    loop {
        panel.turn(&mut t);
    }
}

impl Panel {
    fn turn(&mut self, t: &mut Tmux) {
        match self.view.wait(t) {
            Wake::Layout => return, // hidden, its tab's layout changed: nothing to keep
            Wake::Again => self.drawn = (0, 0), // shown again: every line anew
            Wake::Shown => {}
        }
        grown::leave(t, &self.pane, self.bar > 0);
        self.select.input(t, &self.rows, self.bar, &self.pane);
        go::ask(t, &self.pane, self.select.toward.take());
        let size = grown::ask(t, &self.pane);
        let lines = t.ask(&self.list);
        let Some((width, height, big)) = size else { return }; // the hub was lost: the next turn asks again
        if lines.is_empty() {
            return;
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let mut tabs = model::tabs(&lines);
        record::attach(&mut tabs, &record::read()); // on every draw: no hook fires when a record changes
        self.rows = rows::list(&tabs, now);
        let bar = grown::bar(big, height);
        self.bar = bar;
        self.select.follow(&self.rows, height - bar);
        let shapes = look::shapes(&settings::file::File::from_env()); // the page's `Status marks`, read on every draw like the records: a file, no tmux call
        let mut lines = rows::screen(&self.rows, (self.select.at, self.select.top, self.select.has), (width, height - bar), shapes);
        if bar == 1 {
            lines.insert(0, grown::top(width));
        }
        if self.drawn != (width, height) {
            (self.shown, self.drawn) = (Vec::new(), (width, height)); // reflowed, or hidden meanwhile: all anew
        }
        let mut out = std::io::stdout();
        let _ = out.write_all(draw::changes(&mut self.shown, lines).as_bytes()).and_then(|_| out.flush());
        t.wait(Some(Duration::from_millis(500))); // twice a second: a change shows within a second
    }
}
