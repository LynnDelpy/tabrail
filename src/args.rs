//! What `tabrail` is asked to be, from its arguments: read first in main.rs, before anything touches tmux or the terminal, so a flag it
//! does not know (`tabrail --version` typed into a work pane) is refused instead of turning that pane into a sidebar (GitHub issue #96:
//! the pane was marked `@sidebar`, the tab left every sidebar, and the next `tabrail-tmux restart` respawned it as one, killing its shell).

/// The usage text: the sidebar (no argument; `tabrail-tmux` starts it), the two flags and the modes of the other programs.
pub const USAGE: &str = "usage: tabrail [--version|--help]   (no argument: the sidebar of the tmux pane it runs in, started by tabrail-tmux)\n\
    other modes: --agents | --ci | --conn | --git | --backup | --settings | --keys FILE | --corner | --theme | --hub SESSION SOCKET";

use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Sidebar,
    Hub,
    Agents,
    Ci,
    Conn,
    Git,
    Backup,
    Settings,
    Keys,
    Corner,
    Theme,
    Version,
    Help,
    Unknown,
}

/// The mode `args` (the process's own, the program's name first) ask for. A panel's mode takes what it is given as before, the hub
/// only its two arguments; any other argument is `Unknown`.
pub fn classify(args: &[String]) -> Mode {
    match args.get(1).map(String::as_str) {
        None => Mode::Sidebar,
        Some("--hub") if args.len() == 4 => Mode::Hub,
        Some("--agents") => Mode::Agents,
        Some("--ci") => Mode::Ci,
        Some("--conn") => Mode::Conn,
        Some("--git") => Mode::Git,
        Some("--backup") => Mode::Backup,
        Some("--settings") => Mode::Settings,
        Some("--keys") => Mode::Keys,
        Some("--corner") => Mode::Corner,
        Some("--theme") => Mode::Theme,
        Some("--version") => Mode::Version,
        Some("--help") => Mode::Help,
        Some(_) => Mode::Unknown,
    }
}

/// One write, errors ignored: a reader that closed its end (`tabrail --help | head -1`) is no reason to panic and exit with another status.
pub fn say(mut out: impl Write, text: &str) {
    let _ = out.write_all(format!("{text}\n").as_bytes());
}

/// What `--version`, `--help` and an unknown argument do: print the line and say the exit status (0, 0 and 2); none for a mode that runs.
pub fn answer(mode: &Mode) -> Option<i32> {
    match mode {
        Mode::Version => say(io::stdout(), &format!("tabrail {}", env!("CARGO_PKG_VERSION"))),
        Mode::Help => say(io::stdout(), USAGE),
        Mode::Unknown => {
            say(io::stderr(), USAGE);
            return Some(2);
        }
        _ => return None,
    }
    Some(0)
}

/// Another pane of the sidebar's window that is a sidebar already: its id. `reply` is the one `tmux display` the sidebar makes for its
/// ids (session, pid, window, then the id of every pane of the window with `@sidebar` set); its own pane, a sidebar restarted in
/// its own pane, does not count.
pub fn rival<'a>(reply: &'a str, pane: &str) -> Option<&'a str> {
    reply.split(' ').skip(3).map(str::trim).find(|p| !p.is_empty() && *p != pane)
}

/// The one line a second sidebar prints, and its exit status.
pub fn refuse(other: &str) -> i32 {
    say(io::stderr(), &format!("tabrail: this tab already has a sidebar (pane {other})"));
    2
}

#[cfg(test)]
mod tests;
