//! The dashboard's CI panel, `tabrail --ci` (tabrail-dash runs it in the dashboard's second pane): while its page is
//! shown, runs the command the global option @tabrail_ci names every 30 s (@tabrail_ci_every: the seconds, source.rs)
//! and lists the runs it prints (runs.rs, one per line: id, name, ref, stage, start, state, url, tab-separated): running
//! ones with the time they have run, counted each second, and finished ones for 15 minutes. A command that fails or hangs
//! (at two thirds of the interval it is killed) leaves the rows and marks them `stale` with their age. `j` and `k` or the
//! arrows move the selection, a press selects a row and a second one on it, or Enter, opens the run in place (open.rs): its
//! stages and its log, from the command @tabrail_ci_ctl names. Hidden, nothing runs. Grown (grown.rs) it has the whole page
//! and scrolls every run. Like the agents panel it reaches tmux through the session's hub, and it is
//! no sidebar.
pub(crate) mod age;
mod job;
mod open;
mod parse;
mod runs;
mod screen;
mod select;
mod source;
mod turn;

use crate::control::Tmux;
use crate::grown;
use crate::input::{go, keys};
use crate::shown::{Shown, Wake};
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, thread};

struct Panel {
    view: Shown,
    pane: String,
    bar: usize,            // the rows the back mark takes: 1 while the page is its own (as last asked)
    source: source::Source,
    select: select::Select,
    shown: Vec<String>,    // the lines on screen
    drawn: (usize, usize), // and their size
}

pub fn run() {
    let pane = env::var("TMUX_PANE").expect("runs inside a tmux pane");
    let ids = Command::new("tmux").args(["display", "-p", "-t", &pane, "#{session_id} #{pid} #{window_id} #{pane_active}"])
        .output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let ids: Vec<&str> = ids.split(' ').chain(["", "0", "", ""]).collect();
    // as the agents panel: whole keys, the alternate screen, no cursor, no wrapping, the mouse reported (tmux's own binding
    // gives the pane the keyboard and passes a press on; the wheel moves the selection)
    let _ = Command::new("stty").args(["-icanon", "-echo", "-isig", "-ixon", "icrnl"]).stdin(Stdio::inherit()).status();
    let mut out = std::io::stdout();
    let _ = write!(out, "\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1000h\x1b[?1006h").and_then(|_| out.flush());
    let mut t = Tmux::attach(ids[1], ids[0], &pane, ids[2]).expect("the hub of tmux's control connection");
    let tx = t.tx.clone();
    thread::spawn(move || keys::read(tx));
    let mut panel = Panel { view: Shown::new(ids[0], ids[2]), pane, bar: 0, source: source::Source::new(),
                            select: select::Select::new(ids[3] == "1"), shown: Vec::new(), drawn: (0, 0) };
    loop {
        panel.turn(&mut t);
    }
}

impl Panel {
    fn turn(&mut self, t: &mut Tmux) {
        if !self.view.look(t) {
            self.source.hide();
            self.select.open.iter_mut().for_each(|open| open.hide());
        }
        match self.view.wait(t) {
            Wake::Layout => return,
            Wake::Again => self.drawn = (0, 0), // shown again: every line anew
            Wake::Shown => {}
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        self.select.esc(&mut t.keys, self.bar > 0);
        grown::leave(t, &self.pane, self.bar > 0);
        let rows = self.source.table.view(now);
        self.select.input(std::mem::take(&mut t.keys), &rows);
        self.select.press(&std::mem::take(&mut t.clicks), &rows, self.bar);
        self.opens(t);
        go::ask(t, &self.pane, self.select.toward.take());
        self.source.refresh(t, now);
        let Some((width, height, big)) = grown::ask(t, &self.pane) else { return }; // the hub was lost: the next turn asks again
        let (bar, rows) = (grown::bar(big, height), self.source.table.view(now));
        self.bar = bar;
        self.select.follow(&rows, (height - bar).saturating_sub(1));
        let size = (width, height - bar);
        let mut lines = turn::lines(&mut self.select, &self.source, &rows, size, now);
        if bar == 1 {
            lines.insert(0, grown::top(width));
        }
        if self.drawn != (width, height) {
            (self.shown, self.drawn) = (Vec::new(), (width, height)); // reflowed, or hidden meanwhile: all anew
        }
        let mut out = std::io::stdout();
        let _ = out.write_all(crate::draw::changes(&mut self.shown, lines).as_bytes()).and_then(|_| out.flush());
        if t.keys.is_empty() && t.notes.is_empty() && t.clicks.is_empty() {
            t.wait(Some(turn::pause(&self.select))); // every second: the times count (a key or press that came in during the asks above: at once)
        }
    }
}
