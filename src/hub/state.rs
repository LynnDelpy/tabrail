//! What the hub (hub.rs) keeps for its sidebars: who is connected and what each takes (route.rs), and
//! whose command each of tmux's replies is, in the order the commands went to tmux (a control client's
//! replies come in the order of its commands, flagged 1).
use crate::route::{self, View};
use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::process::ChildStdin;

const SYNC: &str = "display-message -p tabrail-sync";
const SYNC_REPLY: &str = "tabrail-sync";

struct Peer {
    out: UnixStream,
    view: View,
}

pub struct State {
    peers: HashMap<u64, Peer>,
    asked: VecDeque<u64>, // who sent each command tmux has not answered
    tmux: ChildStdin,
    next: u64,
}

impl State {
    pub fn new(tmux: ChildStdin) -> State {
        State { peers: HashMap::new(), asked: VecDeque::new(), tmux, next: 0 }
    }

    /// A sidebar connected: takes everything until it says it is hidden.
    pub fn join(&mut self, out: UnixStream) -> u64 {
        self.next += 1;
        self.peers.insert(self.next, Peer { out, view: View { window: String::new(), shown: true } });
        self.next
    }

    /// True if it was the last one.
    pub fn leave(&mut self, id: u64) -> bool {
        self.peers.remove(&id);
        self.peers.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.peers.is_empty()
    }

    pub fn view(&mut self, id: u64) -> Option<&mut View> {
        self.peers.get_mut(&id).map(|p| &mut p.view)
    }

    /// One command for tmux; its reply is for `id`. Queued and written together: the order of the
    /// queue is the order tmux gets them in, whichever sidebar's thread is quicker.
    pub fn command(&mut self, id: u64, cmd: &str) {
        self.asked.push_back(id);
        let _ = writeln!(self.tmux, "{cmd}").and_then(|_| self.tmux.flush());
    }

    /// A command of the hub's own (the sidebars never see its replies): tmux answers a command with one reply, an `if` with two when its condition
    /// holds (each command it runs has one), so a marker command follows it, and `asked` holds one 0, which no sidebar is, until the marker's reply
    /// comes. The two lines are written under one lock: no sidebar's command is between them.
    pub fn own(&mut self, cmd: &str) {
        self.asked.push_back(0);
        let _ = writeln!(self.tmux, "{cmd}\n{SYNC}").and_then(|_| self.tmux.flush());
    }

    /// The oldest command's reply goes to the sidebar that sent it, if it is still there.
    pub fn reply(&mut self, lines: &[String]) {
        let Some(&id) = self.asked.front() else { return };
        if id == 0 {
            if lines == [SYNC_REPLY] {
                self.asked.pop_front();
            }
            return; // a reply of the hub's own command, or the marker's: the end of it
        }
        self.asked.pop_front();
        let text: String = lines.iter().map(|l| format!("r {l}\n")).chain(["e\n".to_string()]).collect();
        self.send(id, &text);
    }

    /// A notification, to those sidebars that take it.
    pub fn note(&mut self, line: &str) {
        let ids: Vec<u64> = self.peers.iter().filter(|(_, p)| route::wants(&p.view, line)).map(|(i, _)| *i).collect();
        ids.into_iter().for_each(|id| self.send(id, &format!("n {line}\n")));
    }

    /// Tmux is gone: every sidebar ends.
    pub fn gone(&mut self) {
        let ids: Vec<u64> = self.peers.keys().copied().collect();
        ids.into_iter().for_each(|id| self.send(id, "x\n"));
    }

    /// A sidebar that cannot take it within the write timeout (hub.rs) is dropped, not waited for.
    fn send(&mut self, id: u64, text: &str) {
        let sent = self.peers.get_mut(&id).map(|p| p.out.write_all(text.as_bytes()).is_ok());
        if sent == Some(false) {
            self.peers.remove(&id);
        }
    }
}

#[cfg(test)]
mod tests;
