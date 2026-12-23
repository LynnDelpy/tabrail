//! The backup panel's source (backup.rs), the git panel's twin (git/source.rs): the options that name the command (`@tabrail_backup`, its
//! seconds `@tabrail_backup_every`, 300), its rows one command after the other and what each left in the table, the rows kept while
//! it fails or hangs, and how old they are (`Note`, ci/screen.rs). The command is `ci/job.rs`'s, killed at two thirds of the interval.
use super::parse::answer;
use super::rows::Table;
use crate::ci::{job::{Job, Out}, screen::Note};
use crate::control::Tmux;
use std::time::Duration;

/// `@tabrail_backup_every` as seconds: 1 to 86400, else 300.
fn every_of(text: &str) -> i64 {
    text.trim().parse().ok().filter(|e| (1..=86400).contains(e)).unwrap_or(300)
}

/// When the options are read again: after the interval, but in 5 s while no command is named, so that one set on a page that is open starts
/// then and not in minutes.
fn wait(cmd: &str, every: i64) -> i64 {
    if cmd.is_empty() { every.min(5) } else { every }
}

pub struct Source {
    pub table: Table,
    job: Option<Job>,
    cmd: String,                  // @tabrail_backup as the running or last command read it
    every: i64,                   // @tabrail_backup_every, 300
    next: i64,                    // when the next command starts (epoch seconds)
    good: i64,                    // when a command last exited zero (0: never)
    failed: Option<&'static str>, // why the last one gave no good answer
}

impl Source {
    pub fn new() -> Source {
        Source { table: Table::default(), job: None, cmd: String::new(), every: 300, next: 0, good: 0, failed: None }
    }

    /// The page is hidden: no command runs, and one that does is killed. Shown again: a refresh at once.
    pub fn hide(&mut self) {
        self.job = None;
        self.next = 0;
    }

    /// The running command's end, or a new one when it is time.
    pub fn refresh(&mut self, t: &mut Tmux, now: i64) {
        if let Some(job) = &mut self.job {
            let out = job.poll();
            if matches!(out, Out::Waiting) {
                return;
            }
            self.job = None;
            self.settle(out, now);
        }
        if now >= self.next || self.next > now + self.every { // the clock stepped back: not an hour of waiting
            self.start(t, now);
        }
    }

    /// What a command's end left: the rows it printed and the mark of a failure.
    fn settle(&mut self, out: Out, now: i64) {
        match out {
            Out::Waiting => {}
            Out::Done(ok, text) => match answer(&text) {
                Some((rows, stats)) => {
                    self.table.update(rows, stats, ok);
                    (self.good, self.failed) = if ok { (now, None) } else { (self.good, Some("the command failed")) };
                }
                None => self.failed = Some("its output is no rows"),
            },
            Out::Timeout => self.failed = Some("the command timed out"),
        }
    }

    /// Read the options, and run the command they name: another command than the last one's forgets its rows.
    fn start(&mut self, t: &mut Tmux, now: i64) {
        let reply = t.ask("display -p '#{@tabrail_backup_every}|#{@tabrail_backup}'"); // always a bar, so no blank is trimmed off
        let Some((every, cmd)) = reply.first().and_then(|l| l.split_once('|')) else { return };
        self.every = every_of(every);
        if cmd.trim() != self.cmd {
            (self.cmd, self.table, self.good, self.failed) = (cmd.trim().into(), Table::default(), 0, None);
        }
        self.next = now + wait(&self.cmd, self.every);
        if !self.cmd.is_empty() {
            self.job = Job::start(&self.cmd, Duration::from_secs((self.every * 2 / 3).max(1) as u64));
            self.failed = if self.job.is_none() { Some("the command did not start") } else { self.failed };
        }
    }

    pub fn note(&self, now: i64) -> Note {
        match (self.cmd.is_empty(), self.good, self.failed) {
            (true, ..) => Note::Unset,
            (_, 0, None) => Note::First,
            (_, 0, Some(why)) => Note::Down(why),
            (_, good, failed) if failed.is_some() || now - good > 2 * self.every => Note::Stale(now - good),
            _ => Note::Fresh,
        }
    }
}

#[cfg(test)]
mod tests;
