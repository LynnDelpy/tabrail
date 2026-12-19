//! The commands a panel's keys run, with no panel in it (conn.rs: `u` and `d` on a tunnel, ci.rs: `r` and `c` on a run): a `Req` names the program, its
//! arguments and a time limit, `run` starts it (job.rs: one at a time, never through a shell, never killed by the page being
//! hidden), `ask` first puts a question on the panel's last row that `y` answers, and `line` is what that row says, in this
//! order: the question, the last message (a refusal, a failure, the command's own last line: note.rs) and `starting NAME…`
//! while it runs. A key clears the message, a move the question; any key but `y` cancels the question and is used for
//! nothing else. What a command printed is a message only, never a state: `ended` tells the panel to read the state anew.
mod ask;
mod job;
mod note;

use job::Job;
use std::time::Duration;

/// A command to run: `name` is what the messages call it, `text` what the last row says while it runs.
pub struct Req {
    pub name: String,
    pub text: String,
    pub argv: Vec<String>,
    pub limit: Duration,
}

#[derive(Default)]
pub struct Ctl {
    run: Option<(Job, Req)>,
    ask: Option<(String, Req)>,
    note: String,
    quiet: bool,      // the page was hidden while it ran: its end says nothing
    pub ended: bool,  // a command ended since the panel last looked: its rows are stale
}

/// A word that is safe as an argument of ours: not empty, no blank or control character, not an option.
pub fn word(w: &str) -> bool {
    !w.is_empty() && !w.starts_with('-') && !w.chars().any(|c| c.is_whitespace() || c.is_control())
}

impl Ctl {
    /// What the panel's last row says, if anything.
    pub fn line(&self) -> Option<String> {
        if let Some((question, _)) = &self.ask {
            return Some(question.clone());
        }
        Some(self.note.clone()).filter(|n| !n.is_empty()).or_else(|| self.run.as_ref().map(|(_, r)| r.text.clone()))
    }

    /// Whether a command runs: its end is looked for often (conn.rs wakes every 200 ms meanwhile).
    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    /// A message: a refusal that nothing ran for.
    pub fn say(&mut self, text: impl Into<String>) {
        (self.ask, self.note) = (None, text.into());
    }

    /// Whether a command runs; if so, the message says which.
    pub fn busy(&mut self) -> bool {
        let Some(name) = self.run.as_ref().map(|(_, r)| r.name.clone()) else { return false };
        self.note = format!("busy: {name}");
        true
    }

    /// Start `req` unless one runs.
    pub fn run(&mut self, req: Req) {
        if self.busy() {
            return;
        }
        (self.note, self.quiet) = (String::new(), false);
        match Job::start(&req.argv, req.limit) {
            Some(job) => self.run = Some((job, req)),
            None => self.say(format!("{}: could not start", req.name)),
        }
    }

    /// A move: the question and the message go.
    pub fn clear(&mut self) {
        (self.ask, self.note) = (None, String::new());
    }

    /// The command's end, if it has come: its message (none if the page was hidden meanwhile), and the rows to read anew.
    pub fn tick(&mut self) {
        let Some((job, req)) = &mut self.run else { return };
        let Some(text) = note::of(&req.name, job.poll()) else { return };
        self.run = None;
        self.ended = true;
        self.note = if std::mem::take(&mut self.quiet) { String::new() } else { text }; // hidden: no news, and no stale "busy"
    }

    /// The page was hidden: no question, no message, a command that runs goes on (and is still one at a time), its end unsaid.
    pub fn hide(&mut self) {
        (self.ask, self.note, self.quiet) = (None, String::new(), self.run.is_some());
    }
}

#[cfg(test)]
mod tests;
