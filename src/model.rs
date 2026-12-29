//! What the sidebar shows: the session's tabs (one `list-panes` reply) and what each tab is doing; the
//! project groups are groups.rs.
use crate::{name, program, progress};
use std::collections::BTreeMap;

mod tab;
mod wait;
pub use tab::{Seat, Tab};
pub use wait::Wait;

pub const FIELDS: [&str; 33] = [
    "window_id", "window_index", "window_name", "window_active", "@group", "@sidebar",
    "pane_active", "@claude", "@claude_since", "@claude_took", "@finished",
    "pane_command_running", "pane_command_start_time", "pane_command_end_time",
    "pane_command_status", "pane_id", "pane_title", "pane_current_command", "pane_current_path",
    "automatic-rename", "host_short", "@reader", "@reader_slot", "@corner", "@claude_at", "@claude_waits", "@dash", "@progress", "@claude_multi",
    "@gate_push", "@gate_merge", "@gate_wait", "@notify_done",
];   // new names go at the end: the indexes above are read by number (status.rs, name.rs, look/class.rs)
pub const MULTI: usize = 28;   // @claude_multi, the hook's flag (tab.rs)
const _: () = assert!(matches!(FIELDS[MULTI].as_bytes(), b"@claude_multi"));
pub const GATE: usize = 29;   // @gate_push, then @gate_merge: a chat's own values of the gate (the Seat of a Claude pane, tab.rs)
const _: () = assert!(matches!(FIELDS[GATE].as_bytes(), b"@gate_push") && matches!(FIELDS[GATE + 1].as_bytes(), b"@gate_merge"));
pub const WAIT: usize = 31;   // @gate_wait: what a refusal left on a chat's pane (wait.rs), kept on the Seat with the values above
const _: () = assert!(matches!(FIELDS[WAIT].as_bytes(), b"@gate_wait"));
pub const DONE: usize = 32;   // @notify_done: a chat's done switch, `off` or none (the Seat's `done`; the hub reads it too, hub/chats/format.rs)
const _: () = assert!(matches!(FIELDS[DONE].as_bytes(), b"@notify_done"));

/// The command that lists the tabs' own panes of `session` with FIELDS, the sidebar's and the agents panel's: those
/// panes only, as tmux reads /proc (current command and path) for these alone.
pub fn list(session: &str) -> String {
    format!("list-panes -s -t {session} -f '#{{!:#{{@sidebar}}#{{@reader}}#{{@reader_slot}}#{{@corner}}}}' -F '{}'",
            FIELDS.map(|f| format!("#{{{f}}}")).join("\t"))
}

/// One Tab per window from `list-panes -F` lines (FIELDS joined by tabs): its content pane, the active one if there
/// are several, and how many there are and how many run claude; sidebar, reader, reader slot and corner panes are skipped.
pub fn tabs(lines: &[String]) -> Vec<Tab> {
    let mut by_window: BTreeMap<u32, Tab> = BTreeMap::new();
    let mut seen: BTreeMap<u32, (usize, Vec<Seat>)> = BTreeMap::new();   // per window: its content panes, those that run claude
    for line in lines {
        let mut f: Vec<String> = Vec::with_capacity(FIELDS.len());   // collect() would double it past 32 fields: 33 held 64 slots in every Tab, in every sidebar
        f.extend(line.split('\t').map(str::to_string));
        if f.len() < FIELDS.len() || f[5] == "1" || f[21] == "1" || f[22] == "1" || f[23] == "1" {
            continue;
        }
        let index = f[1].parse().unwrap_or(0);
        let (n, claude) = seen.entry(index).or_default();
        *n += 1;
        if f[17] == "claude" {
            claude.push(Seat { pane: f[15].clone(), path: f[18].clone(), push: f[GATE].clone(), merge: f[GATE + 1].clone(), wait: f[WAIT].clone(), done: if f.len() == FIELDS.len() { f[DONE].clone() } else { String::new() } });   // the last field: a TAB in its value is one more field, and the switch is then none (as the bash menu, which takes no such line)
        }
        if by_window.contains_key(&index) && f[6] != "1" {
            continue;
        }
        let dash = !f[26].is_empty() && f[26] != "0"; // as tmux reads the option in a format
        let group = if dash { String::new() } else if f[4].is_empty() { "Default".into() } else { f[4].clone() };
        let name = name::label(&name::Facts {
            window: &f[2], renamed: f[19] == "0", claude: f[17] == "claude",
            title: &f[16], command: &f[17], running: f[11] == "1", path: &f[18], host: &f[20],
        });
        let program = if dash { String::new() } else { program::mark(&name, &f[17]) }; // no mark for what its active panel runs
        let progress = progress::parse(&f[27]);
        let tab = Tab { id: f[0].clone(), name, program, current: f[3] == "1", group, dash, record: None, progress,
                       panes: 0, claude_any: false, claude: Vec::new(), wait: None, f };
        by_window.insert(index, tab);
    }
    for (index, tab) in &mut by_window {
        let (n, claude) = seen.remove(index).unwrap_or_default();
        (tab.panes, tab.claude_any, tab.claude) = (n, !claude.is_empty(), claude);
        tab.wait = tab.chat().and_then(|s| wait::parse(&s.wait));   // the chat's own, whichever pane is active
    }
    by_window.into_values().collect()
}

pub fn ago(seconds: i64) -> String {
    let s = seconds.max(0);
    match s {
        0..=59 => format!("{s}s"),
        60..=3599 => format!("{}m", s / 60),
        _ => format!("{}h{}m", s / 3600, s % 3600 / 60),
    }
}

#[cfg(test)] mod tests;
