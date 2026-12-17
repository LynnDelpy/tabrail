//! What the corner program asks tmux and the terminal, only when something changes: one `tmux` run each,
//! no connection of its own. `fit` puts its pane to the size its block needs in its window's top-right.
use super::big::grown;
use super::block::{cap, small, MIN};
use super::state::State;
use std::ffi::c_ulong;
use std::process::{Command, Stdio};
use std::{thread, time::Duration};

pub fn tmux(args: &[&str]) -> Option<String> {
    let out = Command::new("tmux").args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string())
}

/// The numbers a fit needs: the pane's own size and place, its window's width and height, the sidebar's
/// own width (which a border drag changes before @sidebar_width follows), what the corner was last fitted
/// to (@corner_at: tabrail.tmux's hooks spawn nothing while it holds). A field that can be empty is `-`.
const FITF: &str = "#{pane_width} #{pane_height} #{pane_left} #{pane_top} #{window_width} \
    #{?#{P:#{@sidebar}},#{P:#{?@sidebar,#{pane_width},}},-} #{?@corner_at,#{@corner_at},-} #{window_height}";

pub struct Layout {
    pub wide: usize,
    pub rows: Vec<String>,
    pub menu: Vec<String>, // the item each row holds (big.rs)
}

/// The block for the pane `pane` and the pane to its size and place; None where nothing is open any
/// more or the window has no room for it (the pane is killed, so its program ends), or tmux says nothing.
pub fn fit(st: &mut State, pane: &str) -> Option<Layout> {
    let out = tmux(&["display", "-p", "-t", pane, FITF])?;
    let f: Vec<&str> = out.split(' ').collect();
    let n = |i: usize| f.get(i).and_then(|v| v.parse::<i64>().ok());
    let (pw, ph, mut pl, pt, win, wh) = (n(0)?, n(1)?, n(2)?, n(3)?, n(4)?, n(7)?);
    let (side, at) = (f.get(5).copied().filter(|s| *s != "-").unwrap_or(""), f.get(6).copied().filter(|s| *s != "-").unwrap_or(""));
    let c = cap(win, side, st.grown());
    let laid = if c < MIN || st.items.is_empty() { None } else if st.grown() {
        let (rows, menu) = grown(st, c as usize, wh as usize);
        Some(Layout { wide: c as usize, rows, menu })
    } else {
        small(&st.items, c as usize).map(|(wide, rows)| Layout { wide, rows, menu: Vec::new() })
    };
    let Some(laid) = laid else {
        let _ = tmux(&["kill-pane", "-t", pane]);
        return None;
    };
    let (wide, high) = (laid.wide as i64, laid.rows.len() as i64);
    if pw != wide || ph != high {
        let _ = tmux(&["resize-pane", "-t", pane, "-x", &wide.to_string(), "-y", &high.to_string()]);
        pl = -1;
        thread::sleep(Duration::from_millis(50)); // tmux gives the pane its new size in a loop of its own
    }
    if pl != win - wide || pt != 0 {
        let _ = tmux(&["move-pane", "-t", pane, "-P", "top-right"]);
    }
    let now = format!("{win}-{side}");
    if at != now {
        let _ = tmux(&["set", "-w", "-t", pane, "@corner_at", &now]);
    }
    Some(laid)
}

#[repr(C)]
struct Winsize {
    rows: u16,
    cols: u16,
    xpixel: u16,
    ypixel: u16,
}

extern "C" {
    fn ioctl(fd: i32, request: c_ulong, ...) -> i32;
}

/// Columns and rows of the terminal, asked each time: a resize needs no signal handler.
pub fn size() -> Option<(u16, u16)> {
    let mut ws = Winsize { rows: 0, cols: 0, xpixel: 0, ypixel: 0 };
    (unsafe { ioctl(1, 0x5413, &mut ws as *mut Winsize) } == 0).then_some((ws.cols, ws.rows)) // TIOCGWINSZ, Linux
}
