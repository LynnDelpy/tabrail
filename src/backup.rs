//! The dashboard's backup panel, `tabrail --backup` (tabrail-dash runs it in the bottom row, between connections and btop), the git panel's twin
//! (git.rs): while its page is shown it runs the command the global option @tabrail_backup names every 300 s (@tabrail_backup_every: the seconds,
//! source.rs) and lists what it prints (parse.rs: failed, late, running and ok backups, each state oldest first, the counts in the title), with the
//! age of each row counted each second, and `stale` with its age while the command fails or hangs. `j` and `k` or the arrows move the selection, a
//! press on a row selects it, Enter shows its note and its URL on the last row until the next move. Hidden, nothing runs. Grown (grown.rs) it has
//! the whole page and scrolls every row. It reaches tmux through the session's hub, and it is no sidebar. Nothing is done to a backup from here.
mod parse;
mod rows;
mod screen;
mod select;
mod source;

use crate::control::Tmux;
use crate::input::{go, keys};
use crate::shown::{Shown, Wake};
use crate::grown;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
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
    // as the CI panel: whole keys, the alternate screen, no cursor, no wrapping, the mouse reported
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
        }
        match self.view.wait(t) {
            Wake::Layout => return,
            Wake::Again => { // shown again: every line anew
                self.drawn = (0, 0);
                t.keys.retain(|k| matches!(k, keys::Key::In | keys::Key::Out));
            }
            Wake::Shown => {}
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        grown::leave(t, &self.pane, self.bar > 0);
        let rows = self.source.table.view();
        self.select.input(std::mem::take(&mut t.keys), &rows);
        self.select.press(&std::mem::take(&mut t.clicks), &rows, self.bar);
        go::ask(t, &self.pane, self.select.toward.take());
        self.source.refresh(t, now);
        let Some((width, height, big)) = grown::ask(t, &self.pane) else { return }; // the hub was lost: the next turn asks again
        let (bar, rows) = (grown::bar(big, height), self.source.table.view());
        self.bar = bar;
        self.select.follow(&rows, (height - bar).saturating_sub(2));
        let sel = (self.select.at, self.select.top, self.select.has);
        let mut lines = screen::screen(&rows, sel, (&self.source.table.title(), self.select.text.as_deref()), &self.source.note(now), (width, height - bar), now);
        if bar == 1 {
            lines.insert(0, grown::top(width));
        }
        if self.drawn != (width, height) {
            (self.shown, self.drawn) = (Vec::new(), (width, height)); // reflowed, or hidden meanwhile: all anew
        }
        let mut out = std::io::stdout();
        let _ = out.write_all(crate::draw::changes(&mut self.shown, lines).as_bytes()).and_then(|_| out.flush());
        if t.keys.is_empty() && t.notes.is_empty() && t.clicks.is_empty() {
            t.wait(Some(Duration::from_secs(1))); // every second: the ages count (a key or press that came in during the asks above: at once)
        }
    }
}
