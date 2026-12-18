//! The open run's reads (open.rs): the command's words, a read started for the view shown (`CMD detail URL`, `CMD log URL`), and
//! what its end left.
use super::{clean, stage, Open};
use crate::ci::job::{Job, Out};
use crate::control::Tmux;
use std::time::Duration;

pub(super) const EVERY: i64 = 5; // seconds between two reads of a run that runs
const KEEP: usize = 2000; // lines of a log kept

/// `@tabrail_ci_ctl` as words, through the hub: none if it is unset, and an outer none if the hub was lost.
pub fn ctl(t: &mut Tmux) -> Option<Option<Vec<String>>> {
    let reply = t.ask("display -p '|#{@tabrail_ci_ctl}'"); // always a bar: an unset option is a blank line, which a reply may drop
    let words: Vec<String> = reply.first()?.strip_prefix('|')?.split_whitespace().map(String::from).collect();
    Some(Some(words).filter(|w| !w.is_empty()))
}

/// A URL the command is given: http or https, no blank and no control character.
pub(super) fn url_ok(url: &str) -> bool {
    (url.starts_with("http://") || url.starts_with("https://")) && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

impl Open {
    /// Whether the view shown is to be read now: its time has come (or the clock stepped back), and the run runs or has not
    /// been read since it ended.
    pub(super) fn due(&self, now: i64) -> bool {
        let feed = &self.feeds[usize::from(self.log)];
        self.cmd.is_some() && (now >= feed.next || feed.next > now + EVERY) && (self.live() || !feed.over)
    }

    pub(super) fn start(&mut self, now: i64) {
        let (i, over) = (usize::from(self.log), !self.live());
        let Some(cmd) = self.cmd.as_ref().filter(|_| url_ok(&self.run.url)) else {
            (self.feeds[i].failed, self.feeds[i].over) = (Some("the run has no URL"), true);
            return;
        };
        let argv: Vec<String> = cmd.iter().cloned().chain([if self.log { "log" } else { "detail" }.into(), self.run.url.clone()]).collect();
        self.feeds[i].next = now + EVERY;
        match Job::argv(&argv, Duration::from_secs(20)) {
            Some(job) => self.fetch = Some((job, over)),
            None => self.feeds[i].failed = Some("the command did not start"),
        }
    }

    /// What a read's end left: its data, or the mark of a failure with the data kept.
    pub(super) fn settle(&mut self, out: Out, over: bool, now: i64) {
        let why = match out {
            Out::Done(true, text) if self.log => {
                if self.back == 0 {
                    self.text = clean::lines(&text, KEEP); // scrolled back, the log stands still until the end is in view again
                }
                None
            }
            Out::Done(true, text) => match stage::parse(&text) {
                Some(stages) => {
                    self.stages = stages;
                    None
                }
                None => Some("its output is no stages"),
            },
            Out::Done(false, _) => Some("the command failed"),
            Out::Timeout => Some("the command timed out"),
            Out::Waiting => return,
        };
        let ended = !over && !self.live(); // it ended while this read ran: once more at once
        let feed = &mut self.feeds[usize::from(self.log)];
        feed.next = if ended { 0 } else { now + EVERY };
        feed.failed = why;
        match why {
            None => (feed.at, feed.over, feed.fails) = (now, over, 0),
            Some(_) if over => (feed.fails, feed.over) = (feed.fails + 1, feed.fails + 1 >= 3), // a run that is over is tried three times
            Some(_) => {}
        }
    }
}
