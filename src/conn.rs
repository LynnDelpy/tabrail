//! The dashboard's connections panel, `tabrail --conn` (tabrail-dash runs it in the dashboard's third pane): every two
//! seconds while its page is shown it reads the machine, locally and read-only (scan.rs), and lists the egress pair
//! (@tabrail_egress), the ssh config's tunnels, the VPN interfaces and the interactive ssh sessions (rows.rs): up, degraded
//! or down, with the time each process has run, counted each second. `j` and `k` or the arrows move the selection, Enter
//! shows the details on the last row and a session's tab (select.rs); `u` and `d` take a tunnel up or down by the command
//! `@tabrail_conn_ctl` names (ctl.rs, select/act.rs). The scan runs nothing and forks nothing per tick, the panel never runs ssh
//! itself, only a key runs that command. Hidden, nothing is read (shown.rs). Like the agents panel it reaches tmux through the
//! session's hub, and it is no sidebar. Grown (grown.rs) it has the whole page, its top row the back mark.
mod clean;
mod config;
mod detail;
mod net;
mod procs;
mod rows;
mod scan;
mod screen;
mod select;

use crate::{control::Tmux, draw, grown, input::{go, keys}, shown::{Shown, Wake}};
use std::{env, io::Write, process::{Command, Stdio}, thread, time::{Duration, SystemTime, UNIX_EPOCH}};

struct Panel {
    view: Shown,
    session: String,
    pane: String,
    bar: usize,              // the rows the back mark takes: 1 while the page is its own (as last asked)
    rows: Vec<rows::Row>,
    taken: usize,            // the rows the last-row block took as last drawn (the details wrap)
    next: i64,               // when the next scan is due (epoch seconds)
    select: select::Select,
    shown: Vec<String>,      // the lines on screen
    drawn: (usize, usize),   // and their size
}

pub fn run() {
    let pane = env::var("TMUX_PANE").expect("runs inside a tmux pane");
    let ids = Command::new("tmux").args(["display", "-p", "-t", &pane, "#{session_id} #{pid} #{window_id} #{pane_active}"])
        .output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let ids: Vec<&str> = ids.split(' ').chain(["", "0", "", ""]).collect();
    // as the agents panel: whole keys, the alternate screen, no cursor, no wrapping, the mouse reported (a press on a row shows its details)
    let _ = Command::new("stty").args(["-icanon", "-echo", "-isig", "-ixon", "icrnl"]).stdin(Stdio::inherit()).status();
    let mut out = std::io::stdout();
    let _ = write!(out, "\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1000h\x1b[?1006h").and_then(|_| out.flush());
    let mut t = Tmux::attach(ids[1], ids[0], &pane, ids[2]).expect("the hub of tmux's control connection");
    let tx = t.tx.clone();
    thread::spawn(move || keys::read(tx));
    let mut panel = Panel { view: Shown::new(ids[0], ids[2]), session: ids[0].into(), pane, bar: 0, rows: Vec::new(), taken: 1, next: 0,
                            select: select::Select::new(ids[3] == "1"), shown: Vec::new(), drawn: (0, 0) };
    loop {
        panel.turn(&mut t);
    }
}

impl Panel {
    fn turn(&mut self, t: &mut Tmux) {
        if !self.view.look(t) {
            self.next = 0; // hidden: nothing is read, and the first turn shown reads at once
            self.select.ctl.hide(); // no question, no message; a command that runs ends alone, its end not shown
        }
        match self.view.wait(t) {
            Wake::Layout => return,
            Wake::Again => { self.drawn = (0, 0); t.keys.retain(|k| matches!(k, keys::Key::In | keys::Key::Out)) } // shown again: every line anew, no key typed while hidden
            Wake::Shown => {}
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        self.select.leave(t, &self.pane, self.bar > 0);
        self.select.input(t, &self.rows, self.bar);
        go::ask(t, &self.pane, self.select.toward.take());
        if now >= self.next || self.next > now + 2 || std::mem::take(&mut self.select.ctl.ended) { // the clock stepped back: not an hour of waiting; a command ended: read at once
            if let Some(rows) = scan::run(t, &self.session, now) {
                (self.rows, self.next) = (rows, now + 2);
            }
        }
        let Some((width, height, big)) = grown::ask(t, &self.pane) else { return }; // the hub was lost: the next turn asks again
        self.bar = grown::bar(big, height);
        let (bar, room) = (self.bar, height - self.bar);
        self.select.follow(&self.rows, room.saturating_sub(self.taken)); // the selection first: the details are its row's
        let tail = self.select.ctl.line().map_or_else(|| detail::tail(self.rows.get(self.select.at).filter(|_| self.select.detail),
                                                                      width.saturating_sub(1), room, now), |text| detail::wrap(&text, width.saturating_sub(1), room));
        if tail.len().max(1) != self.taken {
            self.taken = tail.len().max(1);
            self.select.follow(&self.rows, room.saturating_sub(self.taken));
        }
        let mut lines = screen::screen(&self.rows, (self.select.at, self.select.top, self.select.has), &tail, (width, room), now);
        if bar == 1 {
            lines.insert(0, grown::top(width));
        }
        if self.drawn != (width, height) {
            (self.shown, self.drawn) = (Vec::new(), (width, height)); // reflowed, or hidden meanwhile: all anew
        }
        let mut out = std::io::stdout();
        let _ = out.write_all(draw::changes(&mut self.shown, lines).as_bytes()).and_then(|_| out.flush());
        if t.keys.is_empty() && t.clicks.is_empty() && t.notes.is_empty() {
            t.wait(Some(Duration::from_millis(if self.select.ctl.running() { 200 } else { 1000 }))); // each second, 200 ms while a command runs (or at once: a key or press)
        }
    }
}
