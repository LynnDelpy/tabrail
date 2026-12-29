//! menu.rs: the chat gate's entries at the end of a Claude tab's menu (spec chat-gate, story 4; look story 5 adds the done switch, done.rs, last): `Push` and `Merge`, each with blocked, once, allowed and
//! `default` (the chat has no value of its own: the project's line, else the file's value decides, and the entry says which), the chat's current one
//! marked with a tick; and for a chat with a mark (story 5's `@gate_wait`) a ninth, `Review (N)` (`Review` for a merge), which opens lazygit (story 6, tabrail-gate-review) where the
//! `review` row is not off and lazygit is on PATH (lazygit.rs). An entry runs `tabrail-gate set KIND VALUE PANE` (`unset` for default) for the tab's chat, `Tab::chat`: the only Claude pane, else the
//! winner. The values come with the frame's one `list-panes` (model.rs), the file is read here once per write and the origin of the chat's repo is what origins.rs
//! has kept: no tmux call, no `git` and no wait on the frame (an origin not known yet reads `default` with no parenthesis until its answer comes). A tab with no
//! Claude, the dashboard and a file that says `menu off` get none.
use super::clean;
use crate::{draw::Row, model::{Seat, Tab}, settings::file::File};
use std::{collections::HashMap, time::Instant};

mod done;
mod lazygit;
mod origins;
mod review;
use done::{done_entry, TALL_DONE};
pub use lazygit::Lazygit;
pub use origins::Origins;
use review::{review_entry, review_on, Chat, TALL_REVIEW};

const KINDS: [(&str, &str); 2] = [("push", "Push"), ("merge", "Merge")];
const VALUES: [&str; 3] = ["blocked", "once", "allowed"];
const TALL: usize = 22; // rows: the tab's own 8 lines, the 2 separators and 8 entries, the title and the border, and a line of room

/// The items for each Claude tab's menu by tab id; none where no tab runs claude (the frame then read no file).
pub fn read(tabs: &[Tab], file: Option<&File>, origins: &mut Origins, lazygit: &mut Lazygit) -> HashMap<String, Chat> {
    let Some(file) = file.filter(|_| tabs.iter().any(|t| t.claude_any && !t.dash)) else { return HashMap::new() }; // the frame's one read (draw/block.rs): none where no chat runs
    origins.take(); // the answers that came in since the last frame
    let review = review_on(tabs, file, lazygit, Instant::now());
    let chats = items(tabs, file, &mut |path| origins.get(path), review);
    origins.start(); // a lookup for each path with none or an old one, on a thread: this frame has drawn from what was kept
    chats
}

/// `origin` is what is kept for a path: none yet, or the URL of its repo's origin (an inner none for no repo or no origin).
/// `review`: the review is on (not off in the file, lazygit on PATH), so a marked tab's menu has its entry.
fn items(tabs: &[Tab], file: &File, origin: &mut dyn FnMut(&str) -> Option<Option<String>>, review: bool) -> HashMap<String, Chat> {
    if file.get("menu") == Some("off") {
        return HashMap::new();
    }
    let seat = |t: &Tab| t.chat().filter(|_| !t.dash).map(|s| {
        let resolved = origin(&s.path).map(|url| ["push", "merge"].map(|kind| resolve(file, url.as_deref(), kind)));
        (t.id.clone(), Chat { gate: entries(s, resolved), review: if review { review_entry(t.wait.as_ref(), &s.pane) } else { String::new() }, done: done_entry(s) })
    });
    tabs.iter().filter_map(seat).collect()
}

/// What a chat with no value of its own gets: the project's line for the repo's origin, else the file's global value, else blocked (tabrail-gate-resolve).
fn resolve<'a>(file: &'a File, origin: Option<&str>, kind: &str) -> &'a str {
    origin.and_then(|u| file.project(u, kind)).or_else(|| file.get(kind).filter(|v| VALUES.contains(v))).unwrap_or("blocked")
}

/// A separator and four entries for each of Push and Merge, keys 1 to 8; the current value ticked, `default` where the pane has none of its own, with what it
/// resolves to once the repo's origin is known (`resolved`) and never a guess before.
fn entries(s: &Seat, resolved: Option<[&str; 2]>) -> String {
    let mut out = String::new();
    for (i, (kind, label)) in KINDS.iter().enumerate() {
        let own = [s.push.as_str(), s.merge.as_str()][i];
        let own = VALUES.contains(&own).then_some(own); // anything else is no value
        out += " ''";
        let default = resolved.map_or("default".into(), |r| format!("default ({})", r[i]));
        let choices = VALUES.iter().map(|v| (*v, format!("{label} {v}"))).chain([("unset", format!("{label} {default}"))]);
        for (n, (value, name)) in choices.enumerate() {
            let on = if value == "unset" { own.is_none() } else { own == Some(value) };
            out += &format!(" '{}{name}' {} {{ run-shell -b '#{{@tabrail_dir}}/tabrail-gate set {kind} {value} {}' }}", if on { "✓ " } else { "  " },
                            i * 4 + n + 1, clean(&s.pane));
        }
    }
    out
}

/// A tab row's menu text with the chat's entries after its own, if the terminal is tall enough for them: tmux shows no menu taller than its client
/// (the rows are the sidebar's, the window's: a Claude tab's menu is about 20 lines), and Rename and Close must not go for the eight, which Alt+r also has,
/// nor for the Review entry that comes after them (one row more: left out below TALL_REVIEW) and the done switch behind a separator (two rows more, three where Review is
/// there: left out below TALL_DONE and one row above it, whatever the tab has: the others keep their heights).
pub fn extend(mut text: String, row: Option<&Row>, chats: &HashMap<String, Chat>, height: usize) -> String {
    if let Some(chat) = if let Some(Row::Tab(id) | Row::Agent(id)) = row { chats.get(id).filter(|_| height >= TALL) } else { None } {
        text.truncate(text.trim_end().len());
        let review = height >= TALL_REVIEW && !chat.review.is_empty();
        let done = height >= TALL_DONE + usize::from(review);
        // the sidebar keeps this text for each of its rows (`Files::write`): room for what follows and no more, or a push that crosses a power of two doubles the row's memory
        text.reserve_exact(chat.gate.len() + if review { chat.review.len() } else { 0 } + if done { chat.done.len() } else { 0 } + 1);
        text.push_str(&chat.gate);
        if review {
            text.push_str(&chat.review);
        }
        if done {
            text.push_str(&chat.done);
        }
        text.push('\n');
    }
    text
}

#[cfg(test)] mod tests;
