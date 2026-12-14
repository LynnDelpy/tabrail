//! A tab's row in the sidebar: ❯ and lavender for the current tab, the program dimmed after its name
//! and the status at the right edge, after the guides of its group's tree (tree.rs).
use crate::draw::{fg, tree::Lead};
use crate::model::Tab;
use crate::status;

/// The row of `tab` at `width` after `lead`: its guides never cut, its pad part of the label; then the ❯
/// or a blank, a space and the name.
pub fn tab(tab: &Tab, lead: &Lead, width: usize, now: i64) -> String {
    let len = |s: &str| s.chars().count();
    // program after the name, status at the edge; a long name is cut to make room for both, and the
    // program left out where fewer than 8 of the name's characters (all of a shorter one) would show
    let (state, kind) = status::status(tab, now);
    let state = if state.is_empty() { state } else { format!(" {state}") };
    let least = lead.cols + lead.pad + 2 + len(&tab.name).min(8) + 1 + len(&tab.program) + len(&state);
    let prog = if tab.program.is_empty() || least > width { String::new() } else { format!(" {}", tab.program) };
    let full = format!("{}{} {}", " ".repeat(lead.pad), if tab.current { '❯' } else { ' ' }, tab.name);
    let right = len(&prog) + len(&state);
    let room = width.saturating_sub(lead.cols + right);
    // a cut ending in a space loses it: no double space before the program
    let label = if len(&full) > room { full.chars().take(room).collect::<String>().trim_end().into() } else { full };
    let rest = " ".repeat(width.saturating_sub(lead.cols + len(&label) + right));
    let style = if tab.current { fg("current") + "\x1b[1m" } else { fg("tab") };
    format!("{}{style}{label}\x1b[0m{}{prog}{rest}{}{state}\x1b[0m", lead.text, fg("dim"), fg(kind))
}

#[cfg(test)]
mod tests;
