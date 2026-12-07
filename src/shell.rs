//! Claude's background shells: a Claude whose turn is done while a shell it started in the background
//! still runs has status "shell" in its session record, `~/.claude/sessions/<pid>.json` (in
//! $CLAUDE_CONFIG_DIR if set). A tab's Claude that moved its chat to the background shows that
//! session: the record with `jobId` equal to its `parkedJobId`. No hook fires when the shell ends, so
//! the records are read on every redraw, like the timers.
use std::collections::HashMap;
use std::path::PathBuf;
use std::{env, fs};

/// Pane id -> since when (epoch seconds, 0 if not known) a background shell of the Claude it shows runs.
pub fn read() -> HashMap<String, i64> {
    let home = || PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".claude");
    let dir = env::var_os("CLAUDE_CONFIG_DIR").filter(|d| !d.is_empty()).map(PathBuf::from).unwrap_or_else(home);
    let records: Vec<String> = fs::read_dir(dir.join("sessions")).into_iter().flatten().flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| fs::read_to_string(e.path()).ok())
        .collect();
    parse(&records)
}

/// Each record with a tmux pane (`"tmux":"8:@69.%209"`): its own status, or the status of the session
/// whose job it parked.
pub(crate) fn parse(records: &[String]) -> HashMap<String, i64> {
    let job = |id: &str| records.iter().find(|r| field(r, "jobId") == Some(id));
    let mut shells = HashMap::new();
    for r in records {
        let Some((_, pane)) = field(r, "tmux").and_then(|t| t.rsplit_once('.')) else { continue };
        let shown = match field(r, "parkedJobId") {
            Some(id) => match job(id) { Some(s) => s, None => continue },
            None => r,
        };
        if field(shown, "status") == Some("shell") {
            shells.insert(pane.to_string(), number(shown, "statusUpdatedAt").map_or(0, |ms| ms / 1000));
        }
    }
    shells
}

/// A string field as Claude writes it, `"key":"value"`; these values hold no quotes. A key quoted inside
/// another string is escaped there (`\"key\":`), so it never matches.
fn field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let start = json.find(&format!("\"{key}\":\""))? + key.len() + 4;
    json[start..].find('"').map(|end| &json[start..start + end])
}

/// A number field, `"key":123`.
fn number(json: &str, key: &str) -> Option<i64> {
    let start = json.find(&format!("\"{key}\":"))? + key.len() + 3;
    json[start..].split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

#[cfg(test)]
mod tests;
