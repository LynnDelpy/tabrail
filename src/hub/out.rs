//! What tmux says to the hub (hub.rs) over its control connection, as `Up`s. Output of the panes (`%output`, tmux 3.8 sends it unless `no-output`
//! is asked, and `refresh-client -A %N:on` does not bring it back then) goes to the scanner of its pane (watch.rs) in this thread and nowhere
//! else: never queued, never forwarded, never written, and what it finds comes out as tmux commands of the hub's own.
use super::{lock, watch::{Act, Watch}};
use crate::control::Event;
use std::io::{BufRead, BufReader, Read};
use std::sync::{mpsc::Sender, Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use std::thread;

pub enum Up {
    Tmux(Event),
    Cmd(String), // one command of the hub's own, whose reply is for nobody
    Chat(String), // a window's new value of the chat subscription (chats.rs): for the hub alone, no sidebar draws anything for it
}

/// Replies to our commands are %begin … %end blocks flagged 1 (the attach itself is flagged 0);
/// every other line starting with % is a notification. Bytes, not text: a pane's output need not be UTF-8.
pub fn read(out: impl Read, up: Sender<Up>, watch: Arc<Mutex<Watch>>) {
    let (mut ours, mut theirs) = (None::<Vec<String>>, false);
    let (mut rd, mut raw) = (BufReader::with_capacity(64 * 1024, out), Vec::new());
    loop {
        raw.clear();
        if !matches!(rd.read_until(b'\n', &mut raw), Ok(n) if n > 0) {
            break;
        }
        if raw.last() == Some(&b'\n') {
            raw.pop();
            if raw.last() == Some(&b'\r') {
                raw.pop();
            }
        }
        if let Some(rest) = raw.strip_prefix(b"%output ").filter(|_| ours.is_none() && !theirs) {
            output(rest, &up, &watch); // never inside a reply, where a pane's text could start so
            continue;
        }
        let line = String::from_utf8_lossy(&raw).into_owned();
        let end = line.starts_with("%end ") || line.starts_with("%error ");
        if end && ours.is_some() {
            let _ = up.send(Up::Tmux(Event::Reply(ours.take().unwrap_or_default())));
        } else if let Some(lines) = ours.as_mut() {
            lines.push(line);
        } else if theirs {
            theirs = !end;
        } else if line.starts_with("%begin ") {
            (ours, theirs) = if line.ends_with(" 1") { (Some(vec![]), false) } else { (None, true) };
        } else if line.starts_with("%pause ") || line.starts_with("%continue ") {
            // the flood guard's own (watch.rs): no sidebar has anything to draw for them
        } else if line.starts_with("%subscription-changed tabrail-chat ") {
            let _ = up.send(Up::Chat(line)); // the hub's own too: a sidebar would redraw for each change of a chat's state
        } else if line.starts_with("%exit") {
            break;
        } else if line.starts_with('%') && up.send(Up::Tmux(Event::Note(line))).is_err() {
            return;
        }
    }
    let _ = up.send(Up::Tmux(Event::Gone));
}

/// `%12 DATA` of a `%output` line.
fn output(rest: &[u8], up: &Sender<Up>, watch: &Arc<Mutex<Watch>>) {
    let Some(sp) = rest.iter().position(|&b| b == b' ') else { return };
    let acts = lock(watch).line(&rest[..sp], &rest[sp + 1..], Instant::now(), epoch());
    run(acts, up, watch);
}

fn epoch() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The commands go to tmux now, a wait in a thread of its own (a short one, its stack small) that goes on from what the wait leads to; a wait
/// that finds no thread is put right at once (Watch::abandon).
fn run(acts: Vec<Act>, up: &Sender<Up>, watch: &Arc<Mutex<Watch>>) {
    for act in acts {
        match act {
            Act::Cmd(cmd) => drop(up.send(Up::Cmd(cmd))),
            Act::After(pause, w) => {
                let (up2, watch2, w2) = (up.clone(), watch.clone(), w.clone());
                let started = thread::Builder::new().stack_size(64 * 1024).spawn(move || {
                    thread::sleep(pause);
                    let acts = lock(&watch2).wait(w2, Instant::now(), epoch());
                    run(acts, &up2, &watch2);
                });
                if started.is_err() {
                    let acts = lock(watch).abandon(w);
                    run(acts, up, watch);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
