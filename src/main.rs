//! tabrail, the tmux sidebar, running in the left pane of every tab (`tabrail-tmux ensure` starts it): all tabs of the session grouped by project
//! (groups.conf, or the file in tmux option @tabrail_groups) and what each is doing. Left button: go to a tab, fold a group, drag a tab (its ghost:
//! ghost.rs) or group (drag.rs); right button: a menu (menu.rs). While its tab is shown (shown.rs) it redraws when tmux reports a change over its control
//! connection, and every second for the timers and the clock; hidden, it draws nothing and asks tmux only what shown.rs needs. Each turn of its loop: turn.rs.
mod agents;
mod args;
mod backup;
mod ci;
mod conn;
mod control;
mod corner;
mod ctl;
mod drag;
mod draw;
mod frame;
mod ghost;
mod git;
mod groups;
mod grown;
mod head;
mod hub;
mod input;
mod keypage;
mod link;
mod look;
mod menu;
mod model;
mod name;
mod program;
mod progress;
mod row;
mod record;
mod route;
mod settings;
mod status;
mod shown;
mod ssh;
mod theme;
mod timer;
mod turn;
mod width;

use {args::Mode, control::Tmux, std::{env, io::Write, os::unix::process::CommandExt, path::Path, process::{Command, Stdio}, thread}};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode = args::classify(&args); // first of all: an argument tabrail does not know is refused before anything touches tmux (args.rs)
    if let Some(code) = args::answer(&mode) { std::process::exit(code) } // --version and --help: 0; an argument it does not know: 2
    theme::init(&mode); // the colours, once, before anything draws (theme.rs)
    match mode {
        Mode::Hub => return hub::run(&args[2], Path::new(&args[3])), // the session's one control connection (hub.rs)
        Mode::Agents => return agents::run(), // the dashboard's panels, each a mode of its own: agents.rs, ci.rs, conn.rs, git.rs, backup.rs
        Mode::Ci => return ci::run(), Mode::Conn => return conn::run(), Mode::Git => return git::run(), Mode::Backup => return backup::run(),
        Mode::Theme => return theme::print(), // the colours it resolved, `key value` a line: tabrail-pick reads them
        Mode::Settings => return settings::run(), // a popup's page (settings.rs), no tmux pane of its own
        Mode::Keys => return keypage::run(), // the keys page (keypage.rs), the same
        _ => {}
    }
    let dir = env::current_exe().ok().and_then(|p| Some(p.parent()?.parent()?.parent()?.to_path_buf()))
        .expect("binary lives in tabrail/target/release");
    if mode == Mode::Corner {
        return corner::run(dir); // a todo corner's own program (tabrail-corner run execs it)
    }
    let pane = env::var("TMUX_PANE").expect("runs inside a tmux pane");
    let paths = ["act", "move", "nest", "name", "timer", "colour", "groups"].map(|f| format!("{}/tabrail-{f}", dir.display()));
    let [helper, mover, nester, namer, timer, colourer, grouper] = paths.each_ref().map(String::as_str);
    let ids = Command::new("tmux").args(["display", "-p", "-t", &pane, "#{session_id} #{pid} #{window_id} #{P:#{?#{@sidebar},#{pane_id} ,}}"])
        .output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    if let Some(other) = args::rival(&ids, &pane) {
        std::process::exit(args::refuse(other)); // this tab has a sidebar in another pane: a work pane is never turned into one
    }
    let ids: Vec<&str> = ids.split(' ').chain(["0", ""]).collect();
    let (session, view) = (ids[0], shown::Shown::new(ids[0], ids[2]));
    let _ = Command::new("stty").args(["-icanon", "-echo"]).stdin(Stdio::inherit()).status();
    // first of all the cursor home, where draw.rs keeps it: a pane that loses rows takes the ones
    // below the cursor away instead of moving them into the history this pane holds none of. Then
    // the mouse: presses and releases, and moves while a button is held (a drag's ghost). Flushed:
    // stdout holds a line without one, and a hidden sidebar never draws
    let mut out = std::io::stdout();
    let _ = write!(out, "\x1b[H\x1b]2;sidebar\x1b\\\x1b[?25l\x1b[?1002h\x1b[?1006h").and_then(|_| out.flush());
    // resurrect saves the first child of a pane's process, and restores a sidebar from the entry that
    // matches it: a sleep in the sidebar's name stands in for the control client that used to be there
    let _ = Command::new("sleep").arg0(args[0].as_str()).arg("infinity").stdin(Stdio::null()).stdout(Stdio::null())
        .stderr(Stdio::null()).spawn();
    let mut t = Tmux::attach(ids[1], session, &pane, ids[2]).expect("the hub of tmux's control connection");
    let tx = t.tx.clone();
    thread::spawn(move || input::read_clicks(tx));
    t.ask(&format!("set -p -t {pane} @sidebar 1"));
    // its pane keeps no scrollback: with tmux's scroll-on-clear off a repaint's ESC[2J (draw.rs) clears the screen without moving it into the pane's history, and what
    // was there before this started (a resurrect restore writes a pane's saved text back, an older sidebar left its own) goes once. One command per line: each gets its own reply (control.rs).
    t.ask(&format!("set -p -t {pane} scroll-on-clear off"));
    t.ask(&format!("clear-history -t {pane}"));
    let place = menu::Place { pane: &pane, helper, mover, nester, namer, timer, colourer, grouper };
    let source = frame::Source { pane: &pane, list: model::list(session), conf: dir.join("groups.conf"), place, menus: menu::Files::new(ids[1], &pane, t.tx.clone()), keep: Default::default(), follow: true };
    let mut sidebar = turn::Loop { source, view, drag: None, frame: None, shown: Vec::new(), drawn: (0, 0), menu_open: None,
                                   ghost: false };
    loop {
        sidebar.turn(&mut t);
    }
}
