//! What the sidebar shows: the session's tabs (one `list-panes` reply) and what each tab is doing; the
//! project groups are groups.rs.
use crate::{name, program};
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
    f: Vec<String>,
}

/// `@progress`, `STATE;PERCENT;EPOCH`: state 1 normal, 2 error, 3 indeterminate, 4 paused (OSC 9;4; 0 is no option), percent 0 to 100.
pub struct Progress {
    pub state: u8,
    pub percent: u8,
    pub at: i64,
}

/// The option's value, strictly: anything else (a state outside 1 to 4, a percent over 100, a sign, a fourth word) is no progress.
fn progress(raw: &str) -> Option<Progress> {
    let num = |s: &str| (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<i64>().ok()).flatten();
    let mut w = raw.split(';');
    let (state, percent, at) = (num(w.next()?)?, num(w.next()?)?, num(w.next()?)?);
    ((1..=4).contains(&state) && percent <= 100 && w.next().is_none()).then(|| Progress { state: state as u8, percent: percent as u8, at })
}

impl Tab {
    pub fn pane(&self) -> &str {
        &self.f[15]
    }

    /// One of FIELDS by index, empty where a line was short: what status.rs and row.rs read.
    pub(crate) fn field(&self, i: usize) -> &str {
        self.f.get(i).map_or("", String::as_str)
    }
}

/// One Tab per window from `list-panes -F` lines (FIELDS joined by tabs): its content pane, the
/// active one if there are several; sidebar, reader, reader slot and corner panes are skipped.
pub fn tabs(lines: &[String]) -> Vec<Tab> {
    let mut by_window: BTreeMap<u32, Tab> = BTreeMap::new();
    for line in lines {
        let f: Vec<String> = line.split('\t').map(str::to_string).collect();
        if f.len() < FIELDS.len() || f[5] == "1" || f[21] == "1" || f[22] == "1" || f[23] == "1" {
            continue;
        }
        let index = f[1].parse().unwrap_or(0);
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
        let progress = progress(&f[27]);
        let tab = Tab { id: f[0].clone(), name, program, current: f[3] == "1", group, dash, record: None, progress, f };
        by_window.insert(index, tab);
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
