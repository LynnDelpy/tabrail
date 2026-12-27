//! menu.rs: the chat gate's entries at the end of a Claude tab's menu (spec chat-gate, story 4): `Push` and `Merge`, each with blocked, once, allowed and
//! `default` (the chat has no value of its own: the project's line, else the file's value decides, and the entry says which), the chat's current one
//! marked with a tick. An entry runs `tabrail-gate set KIND VALUE PANE` (`unset` for default) for the tab's chat, `Tab::chat`: the only Claude pane, else the
//! winner. The values come with the frame's one `list-panes` (model.rs), the file and the origin of the chat's repo are read here once per write: no tmux call,
//! and `git` only for a path not looked at for a minute. A tab with no Claude, the dashboard and a file that says `menu off` get none.
use super::clean;
use crate::{draw::Row, model::{Seat, Tab}, settings::file::File};
use std::{collections::HashMap, process::{Command, Stdio}, time::{Duration, Instant}};

const KINDS: [(&str, &str); 2] = [("push", "Push"), ("merge", "Merge")];
const VALUES: [&str; 3] = ["blocked", "once", "allowed"];
const KEEP: Duration = Duration::from_secs(60);
const TALL: usize = 22; // rows: the tab's own 8 lines, the 2 separators and 8 entries, the title and the border, and a line of room

/// The origin of the repo at a path as `git remote get-url origin` prints it, which is how `tabrail-gate` names a project: kept for a minute, a path
/// with none included, as a forking sidebar per second would cost more than the menu is worth; a git that does not answer in 2 seconds is none. Each
/// sidebar has its own, and a sidebar that was hidden for a minute asks once for each Claude tab's path when it is shown again.
#[derive(Default)]
pub struct Origins(HashMap<String, (Instant, Option<String>)>);

impl Origins {
    fn get(&mut self, path: &str) -> Option<String> {
        if path.is_empty() { // tmux could not read the pane's directory: `git -C ''` would look in the sidebar's own
            return None;
        }
        if let Some((_, url)) = self.0.get(path).filter(|(at, _)| at.elapsed() < KEEP) {
            return url.clone();
        }
        self.0.retain(|_, (at, _)| at.elapsed() < KEEP); // a path nobody looks at any more goes
        let url = Command::new("timeout").args(["2", "git", "-C", path, "remote", "get-url", "origin"]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()
            .filter(|o| o.status.success()).and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim_end_matches('\n').to_string()).filter(|s| !s.is_empty());
        self.0.insert(path.into(), (Instant::now(), url.clone()));
        url
    }
}

/// The items for each Claude tab's menu by tab id; none, and no file read, where no tab runs claude.
pub fn read(tabs: &[Tab], origins: &mut Origins) -> HashMap<String, String> {
    if !tabs.iter().any(|t| t.claude_any && !t.dash) {
        return HashMap::new();
    }
    items(tabs, &File::from_env(), &mut |path| origins.get(path))
}

fn items(tabs: &[Tab], file: &File, origin: &mut dyn FnMut(&str) -> Option<String>) -> HashMap<String, String> {
    if file.get("menu") == Some("off") {
        return HashMap::new();
    }
    let seat = |t: &Tab| t.chat().filter(|_| !t.dash).map(|s| {
        let url = origin(&s.path);
        (t.id.clone(), entries(s, [resolve(file, url.as_deref(), "push"), resolve(file, url.as_deref(), "merge")]))
    });
    tabs.iter().filter_map(seat).collect()
}

/// What a chat with no value of its own gets: the project's line for the repo's origin, else the file's global value, else blocked (tabrail-gate-resolve).
fn resolve<'a>(file: &'a File, origin: Option<&str>, kind: &str) -> &'a str {
    origin.and_then(|u| file.project(u, kind)).or_else(|| file.get(kind).filter(|v| VALUES.contains(v))).unwrap_or("blocked")
}

/// A separator and four entries for each of Push and Merge, keys 1 to 8; the current value ticked, `default` where the pane has none of its own.
fn entries(s: &Seat, resolved: [&str; 2]) -> String {
    let mut out = String::new();
    for (i, (kind, label)) in KINDS.iter().enumerate() {
        let own = [s.push.as_str(), s.merge.as_str()][i];
        let own = VALUES.contains(&own).then_some(own); // anything else is no value
        out += " ''";
        let choices = VALUES.iter().map(|v| (*v, format!("{label} {v}"))).chain([("unset", format!("{label} default ({})", resolved[i]))]);
        for (n, (value, name)) in choices.enumerate() {
            let on = if value == "unset" { own.is_none() } else { own == Some(value) };
            out += &format!(" '{}{name}' {} {{ run-shell -b '#{{@tabrail_dir}}/tabrail-gate set {kind} {value} {}' }}", if on { "✓ " } else { "  " },
                            i * 4 + n + 1, clean(&s.pane));
        }
    }
    out
}

/// A tab row's menu text with the chat's entries after its own, if the terminal is tall enough for them: tmux shows no menu taller than its client
/// (the rows are the sidebar's, the window's: a Claude tab's menu is about 20 lines), and Rename and Close must not go for the eight, which Alt+r also has.
pub fn extend(mut text: String, row: Option<&Row>, chats: &HashMap<String, String>, height: usize) -> String {
    if let Some(items) = if let Some(Row::Tab(id)) = row { chats.get(id).filter(|_| height >= TALL) } else { None } {
        text.truncate(text.trim_end().len());
        text.push_str(items);
        text.push('\n');
    }
    text
}

#[cfg(test)] mod tests;
