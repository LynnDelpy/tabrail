//! The corner's terminal: its keys one byte at a time off a thread, and its block drawn.
use std::io::{IsTerminal, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;

/// The keys one byte at a time off a thread: nothing echoed, no key able to leave a corner pane behind
/// or wedge it (C-c, C-z, and C-s which would stop its output and never arrive), and tmux's Enter, a CR,
/// turned into the newline. Mouse reporting as the sidebar's: a press picks the row clicked, and without
/// it tmux's own pane menu swallows our menus' release (AGENTS.md).
pub fn keyboard() -> Receiver<u8> {
    let (tx, rx) = channel();
    if std::io::stdin().is_terminal() {
        let _ = Command::new("stty").args(["-icanon", "-echo", "-isig", "-ixon", "icrnl"]).stdin(Stdio::inherit()).status();
        print!("\x1b[?1000h\x1b[?1006h");
        let _ = std::io::stdout().flush();
    }
    thread::spawn(move || {
        for b in std::io::stdin().lock().bytes().map_while(Result::ok) {
            if tx.send(b).is_err() { return; }
        }
    });
    rx
}

/// The block into the pane, no cursor and nothing under it. No wrapping: a row drawn before tmux has
/// resized the pane is cut, not wrapped onto the next one; and nothing is erased to the end of a row.
pub fn draw(rows: &[String]) {
    let mut out = String::from("\x1b[?25l\x1b[?7l\x1b[2J");
    for (i, r) in rows.iter().enumerate() { out += &format!("\x1b[{};1H{r}", i + 1); }
    let mut o = std::io::stdout().lock();
    let _ = o.write_all(out.as_bytes()).and_then(|_| o.flush());
}

