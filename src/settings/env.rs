//! What the settings page reads of the machine, once when it opens: whether `jq`, `lazygit` and `notify-send` are on PATH, whether Claude's settings.json
//! has the gate's hook entry, and the `@tabrail_*` options of tmux.conf. A text match and a PATH search, no parse and no run: the page only
//! looks, and never edits settings.json or a git config.
use std::{env, fs, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::Command};

/// What a settings.json holds for the gate's PreToolUse hook: the command of its entry (`tabrail-gate setup` prints one that has it).
pub const HOOK: &str = "tabrail-gate check";

/// The `@tabrail_*` options of tmux.conf the page lists, read only (tmux option names, not values).
pub const OPTIONS: [&str; 6] = ["@tabrail_ci", "@tabrail_git", "@tabrail_backup", "@tabrail_conn_ctl", "@tabrail_egress", "@tabrail_reader"];

pub struct Env {
    pub jq: bool,
    pub lazygit: bool,
    pub notify_send: bool, // the desktop delivery of the hub (hub/notify.rs)
    pub hook: bool,
    pub dir: String, // tabrail's folder, where `tabrail-gate` lives
    pub options: Vec<(&'static str, Option<String>)>,
}

/// Is there an executable file `name` in a folder of `path`, the text of a PATH (an empty entry is none)?
pub fn find_on(name: &str, path: &str) -> bool {
    path.split(':').filter(|d| !d.is_empty()).any(|d| {
        fs::metadata(Path::new(d).join(name)).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

/// Does the text of a settings.json hold the gate's hook? A text match: no JSON is parsed here.
pub fn hooked(text: &str) -> bool {
    text.contains(HOOK)
}

/// Claude's settings.json: in CLAUDE_CONFIG_DIR, else `~/.claude`.
pub fn claude_settings(config: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    match (config.filter(|s| !s.is_empty()), home.filter(|s| !s.is_empty())) {
        (Some(c), _) => Some(Path::new(c).join("settings.json")),
        (None, Some(h)) => Some(Path::new(h).join(".claude/settings.json")),
        _ => None,
    }
}

/// An option's value: none where it is unset or empty, a note where tmux did not answer (no server: `not set` would be a lie).
fn option(name: &str) -> Option<String> {
    let Some(out) = Command::new("tmux").args(["show-options", "-gqv", name]).output().ok().filter(|o| o.status.success()) else {
        return Some("(tmux did not answer)".into());
    };
    let value = String::from_utf8_lossy(&out.stdout).lines().next()?.trim().to_string();
    (!value.is_empty()).then_some(value)
}

impl Env {
    pub fn read() -> Env {
        let (path, config, home) = (env::var("PATH").unwrap_or_default(), env::var("CLAUDE_CONFIG_DIR").ok(), env::var("HOME").ok());
        let hook = claude_settings(config.as_deref(), home.as_deref()).and_then(|p| fs::read_to_string(p).ok()).is_some_and(|t| hooked(&t));
        let dir = env::current_exe().ok().and_then(|p| Some(p.parent()?.parent()?.parent()?.display().to_string())).unwrap_or_default();
        Env { jq: find_on("jq", &path), lazygit: find_on("lazygit", &path), notify_send: find_on("notify-send", &path), hook, dir, options: OPTIONS.map(|n| (n, option(n))).to_vec() }
    }
}
