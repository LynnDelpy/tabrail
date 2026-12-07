//! tabrail, the tmux sidebar, running in the left pane of every tab (`tabrail-tmux ensure` starts it):
//! all tabs of the session grouped by project (groups.conf, or the file in tmux option @tabrail_groups) and what each is doing. Left button: go to a tab,
//! fold a group, drag a tab (its ghost: ghost.rs) or group (drag.rs); right button: a menu (menu.rs).
//! While its tab is shown (shown.rs) it redraws when tmux reports a change over its control connection,
//! and every second for the timers and the clock; hidden, it draws nothing and asks tmux only what
//! shown.rs needs. Each turn of its loop: turn.rs.
mod control;
mod drag;
mod draw;
mod frame;
mod ghost;
mod groups;
mod head;
mod input;
mod menu;
mod model;
mod name;
mod program;
mod row;
mod shell;
mod shown;
mod ssh;
mod timer;
mod turn;
mod width;

use control::Tmux;
use std::{env, io::Write, process::{Command, Stdio}, thread};

fn main() {
    let pane = env::var("TMUX_PANE").expect("runs inside a tmux pane");
    let dir = env::current_exe().ok().and_then(|p| Some(p.parent()?.parent()?.parent()?.to_path_buf()))
        .expect("binary lives in tabrail/target/release");
    let paths = ["act", "move", "nest", "name", "timer", "colour", "groups"].map(|f| format!("{}/tabrail-{f}", dir.display()));
    let [helper, mover, nester, namer, timer, colourer, grouper] = paths.each_ref().map(String::as_str);
    let ids = Command::new("tmux").args(["display", "-p", "-t", &pane, "#{session_id} #{pid} #{window_id}"])
        .output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let ids: Vec<&str> = ids.split(' ').chain(["0", ""]).collect();
    let (session, menus, view) = (ids[0], menu::Files::new(ids[1], &pane), shown::Shown::new(ids[0], ids[2]));
    let _ = Command::new("stty").args(["-icanon", "-echo"]).stdin(Stdio::inherit()).status();
    let mut t = Tmux::attach(session).expect("tmux -C attach");
    let tx = t.tx.clone();
    thread::spawn(move || input::read_clicks(tx));
    t.ask(&format!("set -p -t {pane} @sidebar 1"));
    let place = menu::Place { pane: &pane, helper, mover, nester, namer, timer, colourer, grouper };
    // the tabs' own panes only: tmux reads /proc (current command and path) for these alone
    let list = format!("list-panes -s -t {session} -f '#{{!:#{{@sidebar}}#{{@reader}}#{{@reader_slot}}#{{@corner}}}}' -F '{}'",
                       model::FIELDS.map(|f| format!("#{{{f}}}")).join("\t"));
    // the mouse: presses and releases, and moves while a button is held (a drag's ghost)
    let _ = write!(std::io::stdout(), "\x1b]2;sidebar\x1b\\\x1b[?25l\x1b[?1002h\x1b[?1006h");
    let source = frame::Source { pane: &pane, list, conf: dir.join("groups.conf"), place, menus, keep: Default::default() };
    let mut sidebar = turn::Loop { source, view, drag: None, frame: None, shown: Vec::new(), drawn: (0, 0), menu_open: None,
                                   ghost: false };
    loop {
        sidebar.turn(&mut t);
    }
}
