//! The list the corner draws: where it is, what tabrail-todo prints of it, and what it says of one item.
use super::state::Size;
use super::Corner;
use super::tmux::tmux;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::env;

/// The list, as tabrail-todo resolves it.
pub fn list_file() -> PathBuf {
    let set = tmux(&["show", "-gv", "@tabrail_todo"]).filter(|f| !f.is_empty());
    let home = env::var("HOME").unwrap_or_default();
    match set {
        Some(f) => PathBuf::from(f.replacen('~', &home, 1)),
        None => PathBuf::from(env::var("XDG_STATE_HOME").unwrap_or(format!("{home}/.local/state"))).join("tabrail/todo"),
    }
}

/// The open list, most important first; none when it cannot be read, so an unreadable list never passes
/// for an empty one and takes every corner away.
pub fn items(dir: &Path) -> Option<String> {
    let out = Command::new(dir.join("tabrail-todo")).arg("list").env("LC_ALL", "C.UTF-8").stdin(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string())
}

impl Corner {
    /// Where the selected item came from and its detail line, as the Grown block shows them: `me · TIME`
    /// for Lynn's own, `FOLDER session ID · TIME` for an agent's.
    pub fn detail(&mut self) {
        self.st.det = Default::default();
        if self.st.size != Size::Detail || self.st.sel.is_empty() { return; }
        let out = Command::new(self.dir.join("tabrail-todo")).args(["show", &self.st.sel]).env("LC_ALL", "C.UTF-8")
            .stdin(Stdio::null()).stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        let mut f = out.trim_end_matches('\n').splitn(3, '\t');
        let (mut o, a, d) = (f.next().unwrap_or("").to_string(), f.next().unwrap_or(""), f.next().unwrap_or(""));
        if let Some(rest) = o.strip_prefix("session ") {   // origin: session ID FOLDER (tabrail-todo add)
            let (id, folder) = rest.split_once(' ').unwrap_or((rest, ""));
            o = format!("{} session {id}", folder.rsplit('/').next().unwrap_or(""));
        }
        let origin = if o.is_empty() { "me".to_string() } else { o };
        self.st.det = [format!("{origin}{}", if a.is_empty() { String::new() } else { format!(" · {a}") }), d.to_string()];
    }
}
