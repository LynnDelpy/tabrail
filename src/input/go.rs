//! The dashboard panels' arrows between panels (agents.rs, ci.rs, git.rs, conn.rs, backup.rs): `←` and `→`, and `↑` on a panel's first row or `↓`
//! on its last (or with no rows), ask tmux to move the keyboard to the panel that lies that way on the page; `j`, `k`, the
//! wheel and an arrow with a row left to step to stay in the panel. tmux only moves the keyboard (`tabrail-dash go`: the
//! geometry, the dashboard's lock, one select-pane): no bare arrow is bound in the root table, the panels read the keys.
use super::keys::Key;
use crate::control::Tmux;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dir {
    Left,
    Right,
    Up,
    Down,
}

/// What a key is to a panel whose selection is on row `at` of `len`: the keyboard moving on (`Err`: an arrow that has no
/// row left to step to, and `←` `→`, which have none), or the key a panel steps by (`Ok`: an arrow is `k` and `j` there).
pub fn route(key: Key, at: usize, len: usize) -> Result<Key, Dir> {
    match key {
        Key::Left => Err(Dir::Left),
        Key::Right => Err(Dir::Right),
        Key::ArrowUp if at == 0 => Err(Dir::Up),
        Key::ArrowDown if at + 1 >= len => Err(Dir::Down),
        Key::ArrowUp => Ok(Key::Up),
        Key::ArrowDown => Ok(Key::Down),
        other => Ok(other),
    }
}

static LAST: Mutex<Option<(Dir, Instant)>> = Mutex::new(None); // the last ask of this panel's process

/// Whether an ask for `dir` at `now` is to go out: a held arrow repeats thirty times a second, and the same ask within a
/// quarter second of the last is dropped (tmux has moved the keyboard by then, or nothing lies that way and each ask would
/// be a bash, a flock and two tmux calls for nothing). A move the other way, or later, goes.
fn due(last: &mut Option<(Dir, Instant)>, dir: Dir, now: Instant) -> bool {
    let fresh = last.map_or(true, |(d, at)| d != dir || now.duration_since(at) > Duration::from_millis(250));
    if fresh {
        *last = Some((dir, now));
    }
    fresh
}

/// The move a panel asked for (its select code leaves it), run by tmux for the pane that asks: `tabrail-dash go` does nothing
/// for a grown panel or one that no longer has the keyboard.
pub fn ask(t: &mut Tmux, pane: &str, dir: Option<Dir>) {
    let Some(dir) = dir.filter(|d| due(&mut LAST.lock().unwrap_or_else(|e| e.into_inner()), *d, Instant::now())) else { return };
    let word = match dir { Dir::Left => "left", Dir::Right => "right", Dir::Up => "up", Dir::Down => "down" };
    t.ask(&format!("run-shell -b -t {pane} \"#{{@tabrail_dir}}/tabrail-dash go '#{{pane_id}}' {word}\""));
}

#[cfg(test)]
mod tests;
