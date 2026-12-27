//! The rows of the settings page, one list the stories of the chat gate add to: a feature that is on or off (its key in the settings file takes
//! `on` or `off`, `on` where the line is missing or reads anything else) or a value that cycles (`blocked`, `once`, `allowed`, `blocked`
//! where it is missing or junk). A feature can need something the machine lacks; it then reads `off` with the reason whatever the file says
//! (a need beats `off`, which beats `on`), and a key does nothing on it. A value row lacks nothing (`missing`): a default can be set before its gate works.
use super::{env::Env, file::File};

pub enum Kind {
    Feature,
    Value,
}

/// What a feature can lack on the machine.
pub enum Need {
    Jq,
    Lazygit,
    Hook, // the gate's entry in Claude's settings.json
}

pub struct Row {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub needs: &'static [Need], // a value row has none that count
}

pub const VALUES: [&str; 3] = ["blocked", "once", "allowed"];

pub const ROWS: [Row; 5] = [
    Row { key: "gate", label: "Push gate", kind: Kind::Feature, needs: &[Need::Jq, Need::Hook] },
    Row { key: "push", label: "  push default", kind: Kind::Value, needs: &[] },
    Row { key: "merge", label: "  merge default", kind: Kind::Value, needs: &[] },
    Row { key: "menu", label: "Chat menu", kind: Kind::Feature, needs: &[] },
    Row { key: "review", label: "Review", kind: Kind::Feature, needs: &[Need::Lazygit] },
];

/// What the file says for a row, the default where it says nothing the row knows.
pub fn value(file: &File, row: &Row) -> &'static str {
    let got = file.get(row.key);
    match row.kind {
        Kind::Feature => if got == Some("off") { "off" } else { "on" },
        Kind::Value => VALUES.iter().find(|v| got == Some(**v)).copied().unwrap_or(VALUES[0]),
    }
}

/// What a key writes on a row: the other of on and off, the next value of the cycle.
pub fn next(row: &Row, now: &str) -> &'static str {
    match row.kind {
        Kind::Feature => if now == "off" { "on" } else { "off" },
        Kind::Value => VALUES[(VALUES.iter().position(|v| *v == now).unwrap_or(0) + 1) % VALUES.len()],
    }
}

/// What a feature lacks on this machine: the reason (`needs jq`) and what to do about it. A value row lacks nothing.
pub fn missing(row: &Row, env: &Env) -> Vec<(String, String)> {
    if matches!(row.kind, Kind::Value) {
        return Vec::new();
    }
    row.needs.iter().filter_map(|need| match need {
        Need::Jq if !env.jq => Some(("needs jq".into(), "install jq".into())),
        Need::Lazygit if !env.lazygit => Some(("needs lazygit".into(), "install lazygit".into())),
        Need::Hook if !env.hook => Some(("needs hook in settings.json".into(), format!("run {}/tabrail-gate setup", env.dir))),
        _ => None,
    }).collect()
}
