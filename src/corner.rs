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
mod list;
mod menus;
mod state;
mod term;
mod tmux;

use list::{items, list_file};
use state::{parse, State};
use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, SystemTime};
use std::{env, fs};
use term::{draw, keyboard};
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
