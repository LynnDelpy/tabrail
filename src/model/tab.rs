//! One tab as the sidebar and the agents panel know it: the fields of its active content pane and what the window's panes add.
use crate::progress::Progress;

/// A content pane of a tab that runs claude, with what the chat gate keeps on it (`@gate_push`, `@gate_merge`: the chat's own values, empty where it has
/// none; `@gate_wait`, `@notify_done`) and where it is (the repo whose project line is the chat's default): the tab's menu is about this pane, not the active one (menu/chat.rs).
pub struct Seat {
    pub pane: String,
    pub path: String,
    pub push: String,
    pub merge: String,
    pub wait: String,   // @gate_wait, raw: what a refusal left (wait.rs)
    pub done: String,   // @notify_done, raw: `off` is the chat's done switch off, anything else on (menu/chat/done.rs)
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
    pub wait: Option<super::Wait>,     // what a refusal left on the chat's pane (`Tab::chat`, `@gate_wait`), as the row and the agents panel say it: wait.rs
    pub(super) claude: Vec<Seat>,      // those panes, in the order `list-panes` gives them
    pub(super) f: Vec<String>,
}

impl Tab {
    pub fn pane(&self) -> &str {
        &self.f[15]
    }

    /// The pane the hook says is the winner while two or more Claudes run (`@claude_multi`), if it is one of this tab's
    /// content panes that runs claude: the window's `@claude*` are its pane's, so is its session record. A flag left by
    /// a Claude that has gone, or an id of another window, names nothing.
    fn winner(&self) -> Option<&str> {
        self.claude.iter().map(|s| s.pane.as_str()).find(|p| *p == self.field(super::MULTI))
    }

    /// The pane whose session record says what Claude does (record.rs): the only one that runs it, the winner of two or
    /// more (none while no flag names one: a record of the wrong Claude would correct the window's state), else the active one.
    pub fn record_pane(&self) -> &str {
        match self.claude.len() {
            0 => self.pane(),
            1 => &self.claude[0].pane,
            _ => self.winner().unwrap_or(""),
        }
    }

    /// The pane that takes the keyboard when a jump shows this tab (Alt+0, the agents panel's Enter), `""` for a tab of
    /// one pane or none that runs claude: the winner, else the first pane that runs claude, as tabrail-jump's awk reads it.
    pub fn jump_pane(&self) -> &str {
        if self.panes < 2 { return ""; }
        self.winner().or(self.claude.first().map(|s| s.pane.as_str())).unwrap_or("")
    }

    /// The Claude pane the tab's chat gate menu and key are about: the only one that runs claude, else `jump_pane`'s (the winner, else the first); none
    /// where no pane runs it. A third place the rule is written: tabrail-jump's awk and tabrail-gate-pick must agree (test/tabrail-gate-test-menu).
    pub fn chat(&self) -> Option<&Seat> {
        let winner = self.winner();
        self.claude.iter().find(|s| Some(s.pane.as_str()) == winner).or(self.claude.first())
    }

    /// One of FIELDS by index, empty where a line was short: what status.rs and row.rs read.
    pub(crate) fn field(&self, i: usize) -> &str {
        self.f.get(i).map_or("", String::as_str)
    }
}
