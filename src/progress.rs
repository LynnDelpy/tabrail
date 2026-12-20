//! What a tab's row shows of the progress its pane reports (`@progress`, tabrail-progress): a one-cell glyph and the percent. Display
//! only: nothing here writes an option. It ends when the program does: the pane's command is a shell again (3 seconds after the last
//! report, 10 for an error, which a failed `run` leaves to be seen) or nothing was reported for 5 minutes (a program that died without
//! clearing, which `tabrail-progress run` keeps from happening to a long build by stamping the option anew).
use crate::model::Tab;

/// `@progress`, `STATE;PERCENT;EPOCH`: state 1 normal, 2 error, 3 indeterminate, 4 paused (OSC 9;4; 0 is no option), percent 0 to 100.
pub struct Progress {
    pub state: u8,
    pub percent: u8,
    pub at: i64,
}

/// The option's value, strictly: anything else (a state outside 1 to 4, a percent over 100, a sign, a fourth word) is no progress.
pub fn parse(raw: &str) -> Option<Progress> {
    let num = |s: &str| (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<i64>().ok()).flatten();
    let mut w = raw.split(';');
    let (state, percent, at) = (num(w.next()?)?, num(w.next()?)?, num(w.next()?)?);
    ((1..=4).contains(&state) && percent <= 100 && w.next().is_none()).then(|| Progress { state: state as u8, percent: percent as u8, at })
}

const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// The glyph (all of one cell), the percent where the state has one, and the colour key of draw::fg.
pub struct Mark {
    pub glyph: char,
    pub percent: Option<u8>,
    pub kind: &'static str,
}

/// A shell in the foreground says its program has ended; `dash` is here and not in name::shell, whose list makes the program mark.
fn shell(command: &str) -> bool {
    matches!(command, "sh" | "bash" | "zsh" | "fish" | "dash")
}

/// The mark of `tab` at `now` (epoch seconds), none for a tab that reports nothing, or no longer.
pub fn mark(tab: &Tab, now: i64) -> Option<Mark> {
    let p = tab.progress.as_ref()?;
    let age = now - p.at;
    if age < -60 {
        return None;   // stamped over a minute ahead (milliseconds, a clock far off): it would never end
    }
    if age > 300 || (shell(tab.field(17)) && age > if p.state == 2 { 10 } else { 3 }) {
        return None;
    }
    let bar = BARS[(usize::from(p.percent) * 8 / 100).min(7)];
    Some(match p.state {
        1 => Mark { glyph: bar, percent: Some(p.percent), kind: "busy" },
        2 => Mark { glyph: '✗', percent: Some(p.percent).filter(|p| *p > 0), kind: "fail" },   // 0: none was ever known
        3 => Mark { glyph: '◌', percent: None, kind: "busy" },
        _ => Mark { glyph: '⏸', percent: Some(p.percent), kind: "dim" },
    })
}

#[cfg(test)]
mod tests;
