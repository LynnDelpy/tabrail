//! A tab's row in the sidebar: ❯ and lavender for the current tab, the program dimmed after its name
//! and the status at the right edge, after the guides of its group's tree (tree.rs).
use crate::draw::{fg, tree::Lead};
use crate::model::{Tab, Wait};
use crate::{progress, status};

/// The row of `tab` at `width` after `lead`: its guides never cut, its pad part of the label; then the ❯
/// or a blank, a space and the name.
pub fn tab(tab: &Tab, lead: &Lead, width: usize, now: i64) -> String {
    let len = |s: &str| s.chars().count();
    // program after the name, status at the edge; a long name is cut to make room for both, and the
    // program left out where fewer than 8 of the name's characters (all of a shorter one) would show.
    // Progress (progress.rs) stands in front of the status: its glyph always, its percent, then the count of a split
    // tab's panes, then the program only where the name keeps those 8 (a tab with no progress and one pane adds nothing). What a refused push or merge left
    // (`⇡2`, model/wait.rs) comes right after the progress and before the count and the program, only where the name keeps its 8; a tab with none adds nothing
    let (state, kind) = status::row_status(tab, now);
    let state = if state.is_empty() { state } else { format!(" {state}") };
    let mark = progress::mark(tab, now);
    let glyph = mark.as_ref().map(|m| format!(" {}", m.glyph));
    // the glyph only where the marker, the status and it fit: a row dragged very narrow never gets wider than it was
    let glyph = glyph.filter(|g| lead.cols + lead.pad + 2 + len(&state) + len(g) <= width).unwrap_or_default();
    let mark = mark.filter(|_| !glyph.is_empty());
    let fixed = lead.cols + lead.pad + 2 + len(&tab.name).min(8);
    let pct = mark.as_ref().and_then(|m| m.percent).map(|p| format!(" {p}%"));
    let pct = pct.filter(|p| fixed + len(&state) + len(&glyph) + len(p) <= width).unwrap_or_default();
    let shown = format!("{glyph}{pct}");
    let waits = tab.wait.as_ref().map(Wait::mark).filter(|w| fixed + len(&state) + len(&shown) + len(w) <= width).unwrap_or_default();
    let edge = len(&shown) + len(&waits);
    let count = panes_mark(tab.panes).filter(|c| fixed + len(&state) + edge + len(c) <= width).unwrap_or_default();
    let least = fixed + 1 + len(&tab.program) + len(&state) + edge + len(&count);
    let prog = if tab.program.is_empty() || least > width { String::new() } else { format!(" {}", tab.program) };
    let full = format!("{}{} {}", " ".repeat(lead.pad), if tab.current { '❯' } else { ' ' }, tab.name);
    let right = len(&count) + len(&prog) + edge + len(&state);
    let room = width.saturating_sub(lead.cols + right);
    // a cut ending in a space loses it: no double space before the program
    let label = if len(&full) > room { full.chars().take(room).collect::<String>().trim_end().into() } else { full };
    let rest = " ".repeat(width.saturating_sub(lead.cols + len(&label) + right));
    let style = if tab.current { fg("current") + "\x1b[1m" } else { fg("tab") };
    let mid = mark.map_or(String::new(), |m| format!("{}{shown}", fg(m.kind)));
    let waits = if waits.is_empty() { waits } else { format!("{}{waits}", fg("wait")) };
    format!("{}{style}{label}\x1b[0m{}{count}{prog}{rest}{mid}{waits}{}{state}\x1b[0m", lead.text, fg("dim"), fg(kind))
}

/// ` ▥2`: the panes of a split tab (two or more), `▥+` from ten, dimmed after the name like the program; none for a tab of one.
fn panes_mark(panes: usize) -> Option<String> {
    (panes >= 2).then(|| if panes < 10 { format!(" ▥{panes}") } else { " ▥+".into() })
}

#[cfg(test)]
mod tests;
