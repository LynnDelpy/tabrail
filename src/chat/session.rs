//! The claude behind the chat, across processes: started with the caller's options; after it ended
//! or a turn failed, the next question starts it again with `--resume <session>` (as it was started
//! under `--no-session-persistence`; on a new conversation when one ended before it named its session).
//! Events from a process before the running one are dropped, which is also how it is let go for
//! being idle (idle.rs) without a word: its Exit never reaches the chat as a crash, and the
//! conversation's id stays, so the next key or question resumes it.
use crate::claude::Claude;
use crate::idle::Idle;
use crate::opts::options;
use crate::stream::Out;
use crate::Event;
use std::sync::mpsc::Sender;
use std::thread;

pub struct Session {
    opts: Vec<String>, // the caller's claude options
    tx: Sender<Event>,
    claude: Option<Claude>,
    gen: u32,        // the running process's number
    id: String,      // the conversation's id
    named: bool,     // the running process reported its session id
    new: bool,       // without an id: start a new conversation, not the caller's -c or -r
    pub ended: bool, // claude ended or a turn failed: the next question starts it again
    idle: Idle,      // when to let it go, and whether a key owes it a start
}

impl Session {
    pub fn new(opts: Vec<String>, tx: Sender<Event>) -> Session {
        Session { opts, tx, claude: None, gen: 0, id: String::new(), named: false, new: false, ended: true,
                  idle: Idle::new() }
    }

    /// Err: why claude did not start.
    pub fn start(&mut self) -> Result<(), String> {
        self.idle.started(); // even if it fails: a dim line once, not one per key
        if let Some(old) = self.claude.take() {
            thread::spawn(move || drop(old)); // it ends on its own thread: the keys and the screen go on
        }
        (self.gen, self.named) = (self.gen + 1, false);
        let opts = match (self.id.as_str(), self.new) {
            _ if self.opts.iter().any(|o| o == "--no-session-persistence") => self.opts.clone(),
            ("", false) => self.opts.clone(),
            ("", true) => options(&self.opts, None),
            (id, _) => options(&self.opts, Some(id)),
        };
        let started = Claude::start(&opts, self.gen, self.tx.clone());
        self.ended = started.is_err();
        self.claude = Some(started.map_err(|e| format!("claude did not start: {e}"))?);
        Ok(())
    }

    /// Let claude go without a word: the screen and the conversation stay, and the process's own
    /// Exit is dropped with its generation, so nothing reads it as a crash (heard).
    fn stop(&mut self) {
        if let Some(old) = self.claude.take() {
            thread::spawn(move || drop(old)); // as start does: the keys and the screen go on
        }
        (self.gen, self.ended) = (self.gen + 1, true);
    }

    /// Every turn of the loop: lets claude go once the idle limit has passed with no turn running.
    pub fn tick(&mut self, turn: bool) {
        if self.idle.over(turn) {
            self.stop();
        }
    }

    /// A key: claude is started again when it was let go for being idle, so its start-up overlaps
    /// the typing. Some: it could not start, which is the caller's dim line. A crash waits for Enter.
    pub fn woke(&mut self) -> Option<String> {
        self.idle.woke().then(|| self.start().err()).flatten()
    }

    pub fn ask(&mut self, text: &str) -> Result<(), String> {
        if self.ended {
            self.start()?;
        }
        if let Some(claude) = &mut self.claude {
            claude.ask(text);
        }
        Ok(())
    }

    /// The running process's events; its session id is kept for --resume, and forgotten when it
    /// ended without naming one (its conversation could not be resumed).
    pub fn heard(&mut self, gen: u32, out: Out) -> Option<Out> {
        match (gen == self.gen, &out) {
            (false, _) => return None,
            (true, Out::Session(id)) => (self.id, self.named) = (id.clone(), true),
            (true, Out::Exit(_)) if !self.named => (self.id, self.new) = (String::new(), true),
            (true, Out::End(_)) => self.idle.active(), // the limit counts from the turn's end
            _ => {}
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests;
