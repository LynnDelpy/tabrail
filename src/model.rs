//! What the sidebar shows: the session's tabs (one `list-panes` reply) and what each tab is doing; the
//! project groups are groups.rs.
use crate::{name, program, progress::{self, Progress}};
use std::collections::BTreeMap;

pub const FIELDS: [&str; 28] = [
    "window_id", "window_index", "window_name", "window_active", "@group", "@sidebar",
    "pane_active", "@claude", "@claude_since", "@claude_took", "@finished",
    "pane_command_running", "pane_command_start_time", "pane_command_end_time",
    "pane_command_status", "pane_id", "pane_title", "pane_current_command", "pane_current_path",
    "automatic-rename", "host_short", "@reader", "@reader_slot", "@corner", "@claude_at", "@claude_waits", "@dash", "@progress",
];   // new names go at the end: the indexes above are read by number (status.rs, name.rs)

/// The command that lists the tabs' own panes of `session` with FIELDS, the sidebar's and the agents panel's: those
/// panes only, as tmux reads /proc (current command and path) for these alone.
pub fn list(session: &str) -> String {
    format!("list-panes -s -t {session} -f '#{{!:#{{@sidebar}}#{{@reader}}#{{@reader_slot}}#{{@corner}}}}' -F '{}'",
            FIELDS.map(|f| format!("#{{{f}}}")).join("\t"))
}

pub struct Tab {
    pub id: String,
    pub name: String,
    pub program: String, // after the name: `· vim`, `✳` for claude, or nothing
    pub current: bool,
    pub group: String,   // empty for the dashboard: it is in none (its window keeps `@group Default`, the sidebar pins it, draw/pin.rs)
    pub dash: bool,      // the session's dashboard tab (`@dash`, tabrail-dash)
    pub record: Option<(String, i64)>, // what its Claude's session record says (record.rs), by frame.rs
    pub progress: Option<Progress>,    // what its pane reports (`@progress`, tabrail-progress), as the row draws it: progress.rs
    pub panes: usize,                  // its content panes (the dashboard's panels too): the row shows a count from two, row.rs
    pub claude_any: bool,              // claude runs in one of them, whichever is active: status.rs, Alt+0 (tabrail-jump)
    claude_pane: String,               // that pane where it is the only one that does ("" for two or more): for the record
    f: Vec<String>,
}

impl Tab {
    pub fn pane(&self) -> &str {
        &self.f[15]
    }

    /// The pane whose session record says what Claude does (record.rs): the only one that runs it, none for two, else the active one.
    pub fn record_pane(&self) -> &str {
        if self.claude_any { &self.claude_pane } else { self.pane() }
    }

    /// One of FIELDS by index, empty where a line was short: what status.rs and row.rs read.
    pub(crate) fn field(&self, i: usize) -> &str {
        self.f.get(i).map_or("", String::as_str)
    }
}

/// One Tab per window from `list-panes -F` lines (FIELDS joined by tabs): its content pane, the active one if there
/// are several, and how many there are and how many run claude; sidebar, reader, reader slot and corner panes are skipped.
pub fn tabs(lines: &[String]) -> Vec<Tab> {
    let mut by_window: BTreeMap<u32, Tab> = BTreeMap::new();
    let mut seen: BTreeMap<u32, (usize, usize, String)> = BTreeMap::new();   // per window: its panes, how many run claude, the last
    for line in lines {
        let f: Vec<String> = line.split('\t').map(str::to_string).collect();
        if f.len() < FIELDS.len() || f[5] == "1" || f[21] == "1" || f[22] == "1" || f[23] == "1" {
            continue;
        }
        let index = f[1].parse().unwrap_or(0);
        let (n, claudes, last) = seen.entry(index).or_default();
        *n += 1;
        if f[17] == "claude" {
            (*claudes, *last) = (*claudes + 1, f[15].clone());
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
                       panes: 0, claude_any: false, claude_pane: String::new(), f };
        by_window.insert(index, tab);
    }
    for (index, tab) in &mut by_window {
        let (n, claudes, last) = &seen[index];
        (tab.panes, tab.claude_any, tab.claude_pane) = (*n, *claudes > 0, if *claudes == 1 { last.clone() } else { String::new() });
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
