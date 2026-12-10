//! The terminal: raw keys (stty, as the sidebar does), the alternate screen, mouse reports (for the
//! wheel) and bracketed paste on, autowrap off (a wide character cannot push a row onto the next);
//! its size from the kernel; its tmux pane kept without scrollback; all of it back on the way out.
use std::ffi::c_ulong;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

static PANE: OnceLock<String> = OnceLock::new(); // this pane, once no_scrollback has found it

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

const TIOCGWINSZ: c_ulong = 0x5413; // Linux

pub fn enter() {
    no_scrollback();
    let _ = Command::new("stty").args(["raw", "-echo"]).stdin(Stdio::inherit()).status();
    write("\x1b[?1049h\x1b[?7l\x1b[?1000h\x1b[?1006h\x1b[?2004h\x1b[2J\x1b[H");
}

/// This pane keeps no tmux scrollback, as the sidebar's does (src/main.rs): with scroll-on-clear
/// off neither the alternate screen `enter` turns on nor a repaint's ESC[2J (main.rs) moves a
/// screen into the pane's history, and what was in the pane before this started (a resurrect
/// restore writes its saved text back) goes once. The pane is found by this terminal, since the
/// reader command unsets TMUX_PANE (tmux.rs); outside tmux nothing is asked, so no other
/// server is reached.
fn no_scrollback() {
    let link = std::fs::read_link("/proc/self/fd/0").ok();
    let tty = link.as_deref().and_then(|p| p.to_str());
    let Some(tty) = tty.filter(|_| std::env::var_os("TMUX").is_some()) else { return };
    let panes = crate::tmux::tmux(&["list-panes", "-a", "-F", "#{pane_tty} #{pane_id}"]);
    let mine = panes.as_deref()
        .and_then(|p| p.lines().find_map(|line| line.strip_prefix(tty)?.strip_prefix(' ')));
    let Some(pane) = mine else { return };
    let _ = PANE.set(pane.to_string());
    let _ = crate::tmux::tmux(&["set", "-p", "-t", pane, "scroll-on-clear", "off",
                                ";", "clear-history", "-t", pane]);
}

/// Drop what the pane's history holds: a pane with fewer rows than before (the bar made small)
/// moved the rows below the cursor, the input's own, into it. Nothing outside tmux.
pub fn drop_history() {
    if let Some(pane) = PANE.get() {
        let _ = crate::tmux::tmux(&["clear-history", "-t", pane]);
    }
}

pub fn leave() {
    write("\x1b[?2004l\x1b[?1006l\x1b[?1000l\x1b[?7h\x1b[0m\x1b[?25h\x1b[?1049l");
    let _ = Command::new("stty").arg("sane").stdin(Stdio::inherit()).status();
}

pub fn write(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes()).and_then(|_| out.flush());
}

/// Columns and rows, asked each time: a resize needs no signal handler.
pub fn size() -> (usize, usize) {
    let mut ws = Winsize { rows: 0, cols: 0, xpixel: 0, ypixel: 0 };
    let ok = unsafe { ioctl(1, TIOCGWINSZ, &mut ws as *mut Winsize) } == 0;
    if ok && ws.cols > 0 && ws.rows > 0 { (ws.cols.into(), ws.rows.into()) } else { (80, 4) }
}
