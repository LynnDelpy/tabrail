//! The agents block, pinned under the header and the dashboard's row (pin.rs, view.rs): a dim `AGENTS`, a line for each Claude chat (its class's mark, the tab's name,
//! its state at the right: look/text.rs), a dim note line under one that `@gate_wait` marks (`push blocked, 2 commits`), a dim `+N more` where the budget cuts, then a dim
//! `PROJECTS` that stands where the blank line before the first group stood. Ordered needs you, failed, working, done, idle, in a class by `@claude_waits`, oldest first,
//! then window order (not the agents panel's tiers: there done and failed are one, and a done chat that was seen is not idle). Every line of an entry, its note too, is a
//! `Row::Agent(window)`: a click goes to that tab, a right click opens its menu (menu.rs, drag.rs); headings and `+N more` are `Row::Nothing`. At most a third of the pane's
//! lines, headings and `+N more` included, none under 20 rows, with the setting off or with no chat: the lines are then draw.rs's own, byte for byte.
use super::{fg, fit, Row};
use crate::look::{self, class::{self, Class}, text};
use crate::{model::{Tab, FIELDS}, settings::file::File};

const MIN: usize = 20; // the rows a pane needs for a block
const WAITS: usize = 25; // @claude_waits, which the agents panel orders by too
const _: () = assert!(matches!(FIELDS[WAITS].as_bytes(), b"@claude_waits"));

/// What the settings file says of the block: it shows (`Agents list`), and with which marks (`Status marks`). Off by default, for a draw that has no file.
#[derive(Clone, Copy, Default)]
pub struct Show {
    pub on: bool,
    pub shapes: bool,
}

/// The settings file, read once a frame and only where a chat runs (the menus share it: menu/chat.rs), and what it says of the block.
pub fn read(tabs: &[Tab]) -> (Option<File>, Show) {
    let file = tabs.iter().any(|t| t.claude_any && !t.dash).then(File::from_env);
    let show = file.as_ref().map_or_else(Show::default, |f| Show::of(f, std::env::var(look::FORCE).ok().as_deref()));
    (file, show)
}

impl Show {
    /// What `file` says of the block and the marks, `force` being `look::FORCE`'s value.
    pub fn of(file: &File, force: Option<&str>) -> Show {
        Show { on: look::agents(file, force), shapes: look::shapes(file) }
    }
}

/// The block's lines and rows, from `AGENTS` to `PROJECTS`; none where it is off, the pane has under 20 rows or no chat runs.
pub fn lines(tabs: &[Tab], (width, height): (usize, usize), now: i64, show: Show) -> (Vec<String>, Vec<Row>) {
    if !show.on || height < MIN || width < 4 {
        return (Vec::new(), Vec::new()); // before any tab is read: a sidebar with the block off or too small pays nothing
    }
    let mut chats: Vec<(Class, &Tab)> = tabs.iter().filter(|t| !t.dash).filter_map(|t| class::of(t, now).map(|c| (c, t))).collect();
    if chats.is_empty() {
        return (Vec::new(), Vec::new());
    }
    chats.sort_by_key(|(c, t)| (rank(*c), t.field(WAITS).parse::<u64>().unwrap_or(u64::MAX))); // stable: window order within a tie
    let sizes: Vec<usize> = chats.iter().map(|(_, t)| 1 + t.wait.is_some() as usize).collect();
    let n = take(&sizes, (height / 3).saturating_sub(2));
    let dim = fg("dim");
    let text = |s: String| format!("{dim}{}\x1b[0m", fit(&s, width));
    let (mut lines, mut rows) = (vec![text(" AGENTS".into())], vec![Row::Nothing]);
    for (class, tab) in &chats[..n] {
        lines.push(entry(tab, *class, width, now, show.shapes));
        rows.push(Row::Agent(tab.id.clone()));
        if let Some(wait) = &tab.wait {
            let note = format!("   {}", wait.note());
            lines.push(text(if note.chars().count() > width { note.chars().take(width - 1).chain("…".chars()).collect() } else { note }));
            rows.push(Row::Agent(tab.id.clone()));
        }
    }
    if n < chats.len() {
        lines.push(text(format!(" +{} more", chats.len() - n)));
        rows.push(Row::Nothing);
    }
    lines.push(text(" PROJECTS".into()));
    rows.push(Row::Nothing);
    (lines, rows)
}

/// The block's order: needs you, failed, working, done, idle.
fn rank(class: Class) -> u8 {
    match class {
        Class::NeedsYou => 0,
        Class::Failed => 1,
        Class::Working => 2,
        Class::Done => 3,
        Class::Idle => 4,
    }
}

/// How many entries (`sizes` lines each, a note included) show in `room` lines: all where they fit, else those that leave a line for `+N more`.
fn take(sizes: &[usize], room: usize) -> usize {
    if sizes.iter().sum::<usize>() <= room {
        return sizes.len();
    }
    let mut used = 0;
    sizes.iter().take_while(|&&s| { used += s; used < room }).count()
}

/// ` ◆ name       waits 2m` at `width`: the state keeps what the name's first 8 characters leave, the name the rest; the shown tab's name is lavender and bold, as a row's.
fn entry(tab: &Tab, class: Class, width: usize, now: i64, shapes: bool) -> String {
    let (glyph, key) = class::mark(class, shapes);
    let (state, kind) = text::text(tab, now);
    let name: String = tab.name.chars().filter(|c| !c.is_control()).collect();
    let room = width - 3;
    let t = state.chars().count().min(room.saturating_sub(name.chars().count().min(8) + 1));
    let style = if tab.current { fg("current") + "\x1b[1m" } else { fg("tab") };
    let right = if t == 0 { String::new() } else { format!(" {}{}", fg(kind), state.chars().take(t).collect::<String>()) };
    format!(" {}{glyph}\x1b[0m {style}{}\x1b[0m{right}\x1b[0m", fg(key), fit(&name, if t == 0 { room } else { room - t - 1 }))
}

#[cfg(test)]
mod tests;
