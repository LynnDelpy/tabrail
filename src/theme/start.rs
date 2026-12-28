//! A process's colours, set once when it starts (main.rs): the settings file, `TABRAIL_PALETTE` and, with Auto switch on, one `tmux display` for the terminal's background.
//! Warnings (an unknown theme, a bad hex) go to stderr here, before anything draws: a sidebar's is its pane's tty, which its first frame overwrites.
use super::{auto, resolve, KEYS};
use crate::{args::{self, Mode}, draw, settings::file::File};
use std::{env, io, process::{Command, Stdio}};

/// Resolve and set the colours for a process of `mode`; the hub, the settings page and the keys page draw none.
pub fn init(mode: &Mode) {
    if matches!(mode, Mode::Hub | Mode::Settings | Mode::Keys) {
        return;
    }
    let file = File::from_env();
    let detect = || auto::pick(&asked(), &env::var("COLORFGBG").unwrap_or_default());
    let (set, warnings) = resolve(&|k| file.get(k).map(String::from), &env::var("TABRAIL_PALETTE").unwrap_or_default(), &detect);
    warnings.iter().for_each(|w| args::say(io::stderr(), w));
    draw::set(set);
}

/// tmux's `#{client_theme}` for this pane's session: empty where tmux does not answer or the client's terminal reports nothing.
fn asked() -> String {
    if env::var_os("TMUX").is_none() {
        return String::new(); // outside tmux there is no server to ask, and the default one is never asked
    }
    let cmd = Command::new("timeout").args(argv(env::var("TMUX_PANE").ok().as_deref())).stdin(Stdio::null()).stderr(Stdio::null()).output();
    cmd.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

/// The arguments of `timeout` for that question: a second at most (a stuck server must not hold a start), for the pane's session where there is a pane.
pub(super) fn argv(pane: Option<&str>) -> Vec<String> {
    let mut a: Vec<String> = ["-k", "1", "1", "tmux", "display", "-p"].map(String::from).into();
    a.extend(pane.into_iter().flat_map(|p| ["-t".to_string(), p.to_string()]));
    a.push("#{client_theme}".into());
    a
}

/// `tabrail --theme`: the colours this process resolved, one `key value` line each (the value six hex digits or `ansi:N`); tabrail-pick reads them.
pub fn print() {
    args::say(io::stdout(), &KEYS.iter().map(|k| format!("{k} {}", draw::hex(k))).collect::<Vec<_>>().join("\n"));
}
