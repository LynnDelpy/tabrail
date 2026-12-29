//! The rows of the settings page, one list the stories of the chat gate add to: a feature that is on or off (its key in the settings file takes
//! `on` or `off`, `on` where the line is missing or reads anything else) or a value that cycles (`blocked`, `once`, `allowed`, `blocked`
//! where it is missing or junk; a `Choice` has a list of its own, the first its default). A feature can need something the machine lacks; it then reads `off` with the reason whatever the file says
//! (a need beats `off`, which beats `on`), and a key does nothing on it. A value row lacks nothing (`missing`): a default can be set before its gate works.
use super::{env::Env, file::File};

pub enum Kind {
    Feature,
    Value,
    Choice(&'static [&'static str]), // a value of its own list, the first the default: Enter cycles it, a machine lacks nothing for it
}

/// What a feature can lack on the machine.
pub enum Need {
    Jq,
    Lazygit,
    Hook, // the gate's entry in Claude's settings.json
    NotifySend, // `notify-send` on PATH, which only the value `desktop` of a Choice row wants (`lacks`)
}

pub struct Row {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub needs: &'static [Need], // a value row has none that count
    pub note: &'static str, // said beside the value (`after a restart`): a row read once at a sidebar's start
}

pub const VALUES: [&str; 3] = ["blocked", "once", "allowed"];

pub const ROWS: [Row; 12] = [
    Row { key: "gate", label: "Push gate", kind: Kind::Feature, needs: &[Need::Jq, Need::Hook], note: "" },
    Row { key: "push", label: "  push default", kind: Kind::Value, needs: &[], note: "" },
    Row { key: "merge", label: "  merge default", kind: Kind::Value, needs: &[], note: "" },
    Row { key: "menu", label: "Chat menu", kind: Kind::Feature, needs: &[], note: "" },
    Row { key: "review", label: "Review", kind: Kind::Feature, needs: &[Need::Lazygit], note: "" },
    Row { key: "marks", label: "Status marks", kind: Kind::Choice(&["dots", "shapes"]), needs: &[], note: "" },
    Row { key: "agents", label: "Agents list", kind: Kind::Feature, needs: &[], note: "" },
    // the theme rows (theme.rs): the names are its NAMES, each row's first its default; read once, when a sidebar, panel or corner starts
    Row { key: "theme", label: "Theme", kind: Kind::Choice(&["catppuccin-mocha", "catppuccin-latte", "tokyo-night", "gruvbox", "terminal"]), needs: &[], note: "after a restart" },
    Row { key: "light-theme", label: "Light theme", kind: Kind::Choice(&["catppuccin-latte", "catppuccin-mocha", "tokyo-night", "gruvbox", "terminal"]), needs: &[], note: "when Auto is on" },
    Row { key: "dark-theme", label: "Dark theme", kind: Kind::Choice(&["catppuccin-mocha", "catppuccin-latte", "tokyo-night", "gruvbox", "terminal"]), needs: &[], note: "when Auto is on" },
    Row { key: "auto-theme", label: "Auto switch", kind: Kind::Choice(&["off", "on"]), needs: &[], note: "after a restart" },
    // the hub's delivery of a chat's change (hub/notify.rs: a test compares NAMES with this list): read at each change, `desktop` needs notify-send
    Row { key: "notify", label: "Notify", kind: Kind::Choice(&["off", "message", "bell", "desktop"]), needs: &[Need::NotifySend], note: "" },
];

/// What the file says for a row, the default where it says nothing the row knows.
pub fn value(file: &File, row: &Row) -> &'static str {
    let got = file.get(row.key);
    match row.kind {
        Kind::Feature => if got == Some("off") { "off" } else { "on" },
        Kind::Value => VALUES.iter().find(|v| got == Some(**v)).copied().unwrap_or(VALUES[0]),
        Kind::Choice(all) => all.iter().find(|v| got == Some(**v)).copied().unwrap_or(all[0]),
    }
}

/// What a key writes on a row: the other of on and off, the next value of the cycle.
pub fn next(row: &Row, now: &str) -> &'static str {
    match row.kind {
        Kind::Feature => if now == "off" { "on" } else { "off" },
        Kind::Value => VALUES[(VALUES.iter().position(|v| *v == now).unwrap_or(0) + 1) % VALUES.len()],
        Kind::Choice(all) => all[(all.iter().position(|v| *v == now).unwrap_or(0) + 1) % all.len()],
    }
}

/// What a feature lacks on this machine: the reason (`needs jq`) and what to do about it. A value row lacks nothing.
pub fn missing(row: &Row, env: &Env) -> Vec<(String, String)> {
    if !matches!(row.kind, Kind::Feature) {
        return Vec::new();
    }
    row.needs.iter().filter_map(|need| match need {
        Need::Jq if !env.jq => Some(("needs jq".into(), "install jq".into())),
        Need::Lazygit if !env.lazygit => Some(("needs lazygit".into(), "install lazygit".into())),
        Need::Hook if !env.hook => Some(("needs hook in settings.json".into(), format!("run {}/tabrail-gate setup", env.dir))),
        _ => None,
    }).collect()
}

/// What a Choice row lacks for its value `now`: `desktop` wants `notify-send`. The row stays switchable (a key moves off the value), the hub runs nothing for it and falls back to nothing.
pub fn lacks(row: &Row, env: &Env, now: &str) -> Vec<(String, String)> {
    let wants = matches!(row.kind, Kind::Choice(_)) && now == "desktop" && row.needs.iter().any(|n| matches!(n, Need::NotifySend));
    if wants && !env.notify_send { vec![("needs notify-send".into(), "install notify-send (libnotify)".into())] } else { Vec::new() }
}
