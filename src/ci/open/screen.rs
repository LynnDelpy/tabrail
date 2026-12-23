//! The open run's screen (open.rs): the run's line on top (the list's), its stages one row each with the running one marked and
//! its time counted, or the log's last lines, or what the list gave when no command answers; on the last row the run's URL,
//! and right of it what the view must say: `log`, `gone`, `stale 2m` (the last read failed), or why there is nothing yet; above it
//! the legend of the keys (legend.rs), from a panel of five rows.
use super::{legend::{body, legend}, stage::Stage, Open};
use crate::ci::age::{ago, elapsed};
use crate::ci::runs::State;
use crate::ci::screen::{line, mark, widths};
use crate::draw::{fg, fit};

pub(super) fn row(width: usize, kind: &str, text: &str) -> String {
    format!("{}{}\x1b[0m", fg(kind), fit(text, width))
}

/// What the list gave, for a run no command has described.
fn given(o: &Open, width: usize, now: i64) -> Vec<String> {
    let r = &o.run;
    let time = if r.state.live() { format!("  {}", elapsed(now - r.start)) } else { String::new() };
    let mut rows = vec![format!("name     {}", r.name), format!("ref      {}", r.branch)];
    if !r.stage.is_empty() {
        rows.push(format!("stage    {}", r.stage));
    }
    rows.extend([format!("state    {}{time}", r.state.word()), format!("started  {} ago", ago(now - r.start))]);
    rows.iter().map(|l| row(width, "tab", &format!("  {l}"))).collect()
}

fn stages(o: &Open, width: usize, n: usize, now: i64) -> Vec<String> {
    let time = |s: &Stage| match s.state {
        State::Running => elapsed(s.secs + (if o.live() { now } else { o.feeds[0].at } - o.feeds[0].at).max(0)), // not while the run is over
        State::Queued => String::new(),
        _ => elapsed(s.secs),
    };
    let tw = o.stages.iter().map(|s| time(s).chars().count()).max().unwrap_or(0);
    let nw = o.stages.iter().map(|s| s.name.chars().count()).max().unwrap_or(0).min(width.saturating_sub(7 + tw));
    o.stages.iter().skip(o.top).take(n).map(|s| {
        let (glyph, kind) = mark(s.state);
        let name = fg(if s.state == State::Running { "current" } else { "tab" });
        format!("{}  {}{glyph}  {name}{}  {}{:>tw$}\x1b[0m", fg("current"), fg(kind), fit(&s.name, nw), fg(kind), time(s))
    }).collect()
}

fn log(o: &Open, width: usize, n: usize) -> Vec<String> {
    let f = &o.feeds[1];
    let end = o.text.len().saturating_sub(o.back);
    let lines: Vec<String> = o.text[end.saturating_sub(n)..end].iter().map(|l| row(width, "dim", l)).collect();
    match (lines.is_empty(), o.has_cmd(), f.at, f.failed) {
        (false, ..) => lines,
        (_, false, ..) => vec![row(width, "dim", "  no @tabrail_ci_ctl (README)")],
        (_, _, 0, None) => vec![row(width, "dim", "  waiting for the log")],
        (_, _, 0, _) => vec![row(width, "dim", "  no log yet")],
        _ => vec![row(width, "dim", "  the log is empty")],
    }
}

fn last(o: &Open, width: usize, now: i64) -> String {
    if let Some(say) = &o.msg {
        return row(width, "current", say);
    }
    let f = &o.feeds[usize::from(o.log)];
    let mut tags: Vec<String> = [(o.log, "log"), (o.gone, "gone")].iter().filter(|(on, _)| *on).map(|(_, t)| t.to_string()).collect();
    if let Some(why) = f.failed {
        tags.push(if f.at > 0 { format!("stale {}", ago(now - f.at)) } else { why.into() });
    }
    let tags = tags.join("  ").chars().take(width.saturating_sub(10)).collect::<String>();
    let url = if o.run.url.is_empty() { "no URL" } else { &o.run.url };
    let gap = if tags.is_empty() { 0 } else { 2 };
    format!("{}{}{}{}{tags}\x1b[0m", fg("current"), fit(url, width.saturating_sub(tags.chars().count() + gap)), " ".repeat(gap), fg("fail"))
}

/// The panel's `(width, height)` lines for the open run at `now`.
pub fn screen(o: &Open, (width, height): (usize, usize), now: i64) -> Vec<String> {
    let (width, (n, keys), clock) = (width.saturating_sub(1), body(height), o.clock(now)); // a run that is gone stands still
    let mut lines = vec![line(&o.run, false, widths(&[&o.run], width, clock), clock)];
    lines.extend(match (o.log, o.stages.is_empty()) {
        (true, _) => log(o, width, n),
        (false, true) => given(o, width, clock),
        (false, false) => stages(o, width, n, now),
    });
    lines.resize(height.saturating_sub(1 + usize::from(keys)), String::new());
    lines.truncate(height.saturating_sub(1 + usize::from(keys)));
    if keys {
        lines.push(legend(o, width).unwrap_or_default());
    }
    if height > 0 {
        lines.push(last(o, width, now));
    }
    lines
}

#[cfg(test)]
mod tests;
