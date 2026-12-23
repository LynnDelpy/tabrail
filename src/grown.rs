//! A dashboard panel that has the whole page (tabrail-dash grow; the agents, CI, git and backup panels, agents.rs, ci.rs, git.rs and backup.rs): its top
//! row is the back mark, a left click on it or Esc gives the page back. tmux does the resizing (tabrail-dash shrink), the
//! panel only asks, and learns it is grown from the pane option @dash_big, which it reads with its size.
use crate::control::Tmux;
use crate::draw::{fg, fit};
use crate::input::{keys::Key, Click};

/// The pane's width and height and whether it is grown; none if the hub was lost.
pub fn ask(t: &mut Tmux, pane: &str) -> Option<(usize, usize, bool)> {
    let reply = t.ask(&format!("display -p -t {pane} '#{{pane_width}} #{{pane_height}} #{{?@dash_big,1,0}}'"));
    let n: Vec<usize> = reply.first()?.split(' ').filter_map(|v| v.parse().ok()).collect();
    let [width, height, big] = n[..] else { return None };
    Some((width, height, big == 1))
}

/// The rows the back mark takes: one, while grown and there is a second row for the panel's own.
pub fn bar(big: bool, height: usize) -> usize {
    usize::from(big && height > 1)
}

/// The back mark's row.
pub fn top(width: usize) -> String {
    format!("{}{}\x1b[0m", fg("current"), fit("◂ back   Esc", width))
}

/// Esc and a left press on the top row, taken out of `keys` and `clicks`: Esc is none of the panel's own keys, and the top
/// row holds no row. Only while `big` is a press on it one: true if the page is to go back.
fn split(keys: &mut Vec<Key>, clicks: &mut Vec<Click>, big: bool) -> bool {
    let on_top = |c: &Click| !c.right && !c.release && !c.motion && c.row == 1;
    let esc = keys.contains(&Key::Esc);
    keys.retain(|k| *k != Key::Esc);
    let hit = big && clicks.iter().any(on_top);
    if big {
        clicks.retain(|c| !on_top(c));
    }
    big && (esc || hit)
}

/// The page goes back if Esc or the back mark said so: tmux runs `tabrail-dash shrink`.
pub fn leave(t: &mut Tmux, pane: &str, big: bool) {
    if split(&mut t.keys, &mut t.clicks, big) {
        t.ask(&format!("run-shell -b -t {pane} \"#{{@tabrail_dir}}/tabrail-dash shrink '#{{window_id}}'\""));
    }
}

#[cfg(test)]
mod tests;
