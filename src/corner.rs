//! `tabrail --corner`: a todo corner's own program, in the floating pane tabrail-corner makes in the top
//! right of every tab (`tabrail-corner run` execs it). It draws the list small, or grown with the keys
//! (act.rs, field.rs) once a click or the hook gives it the keyboard, and again within a second of the
//! list's file changing. While nothing changes it makes no tmux call and runs nothing: it waits a second
//! on the terminal's keys, compares the file's time and asks for the terminal's size, all without a fork.
mod act;
mod big;
mod block;
mod field;
mod keys;
mod menus;
mod state;
mod tmux;

use state::{parse, Size, State};
use std::io::{IsTerminal, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, SystemTime};
use std::{env, fs, thread};
use tmux::{fit, size, tmux};

pub struct Corner {
    st: State,
    pane: String,
    server: String,        // the tmux server's pid, in the names of the menu files
    menu: Vec<String>,     // the item each row of the grown block holds
    run: Option<PathBuf>,  // where the menu files go (menus.rs)
    wrote: String,         // what they were written for
    dir: PathBuf,          // tabrail's folder: tabrail-todo is there
}

/// The list, as tabrail-todo resolves it.
fn list_file() -> PathBuf {
    let set = tmux(&["show", "-gv", "@tabrail_todo"]).filter(|f| !f.is_empty());
    let home = env::var("HOME").unwrap_or_default();
    match set {
        Some(f) => PathBuf::from(f.replacen('~', &home, 1)),
        None => PathBuf::from(env::var("XDG_STATE_HOME").unwrap_or(format!("{home}/.local/state"))).join("tabrail/todo"),
    }
}

/// The open list, most important first; none when it cannot be read, so an unreadable list never passes
/// for an empty one and takes every corner away.
fn items(dir: &std::path::Path) -> Option<String> {
    let out = Command::new(dir.join("tabrail-todo")).arg("list").env("LC_ALL", "C.UTF-8").stdin(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string())
}

pub fn run(dir: PathBuf) {
    let Ok(pane) = env::var("TMUX_PANE") else { return }; // never touch the pane in front of us
    let Some(info) = tmux(&["display", "-p", "-t", &pane, "#{pid} #{pane_floating_flag} #{pane_active}"]) else { return };
    let f: Vec<&str> = info.split(' ').collect();
    match f.get(1) {
        Some(&"0") => { let _ = tmux(&["kill-pane", "-t", &pane]); return } // restored into the layout
        Some(&"1") => {}
        _ => return,
    }
    let _ = tmux(&["set", "-p", "-t", &pane, "@corner", "1", ";", "set", "-pu", "-t", &pane, "@corner_big"]);
    let rx = keyboard();
    let file = list_file();
    let mut c = Corner { st: State::new(), pane, server: f[0].into(), menu: Vec::new(), run: menus::run_dir(), wrote: String::new(), dir };
    if f.get(2) == Some(&"1") { c.press(keys::Ev::Grow); }   // respawned in the pane that has the keyboard
    let (mut seen, mut last) = (None::<SystemTime>, size());
    loop {
        let now = fs::metadata(&file).and_then(|m| m.modified()).ok();
        if c.st.again || now != seen {
            (c.st.again, seen) = (false, now);   // stamped first: a write during the draw is seen next tick
            if let Some(list) = items(&c.dir) {
                c.st.items = parse(&list);
                c.st.pick();
                c.detail();
                let Some(laid) = fit(&mut c.st, &c.pane) else { return };
                c.menu = laid.menu;
                draw(&laid.rows);
                c.write_menus();
            }
        }
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(b) => { if let Some(ev) = keys::decode(&rx, b) { c.press(ev); } }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let now_size = size();
        if now_size != last { (last, c.st.again) = (now_size, true); }   // resized: the block is cut to it
    }
}

/// The keys one byte at a time off a thread: nothing echoed, no key able to leave a corner pane behind
/// or wedge it (C-c, C-z, and C-s which would stop its output and never arrive), and tmux's Enter, a CR,
/// turned into the newline. Mouse reporting as the sidebar's: a press picks the row clicked, and without
/// it tmux's own pane menu swallows our menus' release (AGENTS.md).
fn keyboard() -> std::sync::mpsc::Receiver<u8> {
    let (tx, rx) = channel();
    if std::io::stdin().is_terminal() {
        let _ = Command::new("stty").args(["-icanon", "-echo", "-isig", "-ixon", "icrnl"]).stdin(Stdio::inherit()).status();
        print!("\x1b[?1000h\x1b[?1006h");
        let _ = std::io::stdout().flush();
    }
    thread::spawn(move || {
        for b in std::io::stdin().lock().bytes().map_while(Result::ok) {
            if tx.send(b).is_err() { return; }
        }
    });
    rx
}

/// The block into the pane, no cursor and nothing under it. No wrapping: a row drawn before tmux has
/// resized the pane is cut, not wrapped onto the next one; and nothing is erased to the end of a row.
fn draw(rows: &[String]) {
    let mut out = String::from("\x1b[?25l\x1b[?7l\x1b[2J");
    for (i, r) in rows.iter().enumerate() { out += &format!("\x1b[{};1H{r}", i + 1); }
    let mut o = std::io::stdout().lock();
    let _ = o.write_all(out.as_bytes()).and_then(|_| o.flush());
}

impl Corner {
    /// Where the selected item came from and its detail line, as the Grown block shows them: `me · TIME`
    /// for Lynn's own, `FOLDER session ID · TIME` for an agent's.
    fn detail(&mut self) {
        self.st.det = Default::default();
        if self.st.size != Size::Detail || self.st.sel.is_empty() { return; }
        let out = Command::new(self.dir.join("tabrail-todo")).args(["show", &self.st.sel]).env("LC_ALL", "C.UTF-8")
            .stdin(Stdio::null()).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        let mut f = out.trim_end_matches('\n').splitn(3, '\t');
        let (mut o, a, d) = (f.next().unwrap_or("").to_string(), f.next().unwrap_or(""), f.next().unwrap_or(""));
        if let Some(rest) = o.strip_prefix("session ") {   // origin: session ID FOLDER (tabrail-todo add)
            let (id, folder) = rest.split_once(' ').unwrap_or((rest, ""));
            o = format!("{} session {id}", folder.rsplit('/').next().unwrap_or(""));
        }
        let origin = if o.is_empty() { "me".to_string() } else { o };
        self.st.det = [format!("{origin}{}", if a.is_empty() { String::new() } else { format!(" · {a}") }), d.to_string()];
    }
}
