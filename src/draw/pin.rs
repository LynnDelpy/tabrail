//! The sidebar's pinned row (draw.rs): the session's dashboard (`@dash`, tabrail-dash) as one row of its own right under the
//! header, above every group and in none (model.rs gives its tab no group; its window keeps `@group Default` for resurrect and
//! Alt+0). Its own glyph and colour where a tab row has a blank, then the name: no program mark, no status. It is a `Row::Tab`
//! like any, so a click on it, the hit tests and the menu files that follow the rows stay positional (ghost.rs); its menu offers
//! Close only (menu.rs) and the drag code sees its row as a blank one (`unpin`): nothing drags it, nothing drops on it (a tab let go
//! over it lands where its ghost last stood, as over any blank row), and a group's ghost never takes the rows above it (`below`).
//! draw.rs's "blank line before a top-level tree once a row is drawn" now also stands between this row and the first group, and
//! after it when it is the only row. The row reads the window's own name (a renamed dashboard shows it); a second `@dash` window,
//! which `tabrail-tmux ensure` closes, would be a second row, not a hidden unreachable one.
use super::{fg, fit, Row};
use crate::model::Tab;

const GLYPH: &str = "▦";

/// The screen's first lines and rows: the blank header line, then a row for the dashboard.
pub fn top(tabs: &[Tab], width: usize) -> (Vec<String>, Vec<Row>) {
    let (mut lines, mut rows) = (vec![String::new()], vec![Row::Nothing, Row::Nothing]);
    for tab in tabs.iter().filter(|t| t.dash) {
        lines.push(row(tab, width));
        rows.push(Row::Tab(tab.id.clone()));
    }
    (lines, rows)
}

/// How many lines `top` makes: the header and a row for each dashboard.
#[cfg(test)]
pub fn lines(tabs: &[Tab]) -> usize {
    1 + tabs.iter().filter(|t| t.dash).count()
}

/// ` ▦ dashboard` at `width`; while it is the current tab the glyph gives way to ❯, lavender and bold, as any tab row has it.
fn row(tab: &Tab, width: usize) -> String {
    if width < 4 {
        return " ".repeat(width); // not even the glyph and a letter fit
    }
    let (mark, style) = if tab.current { ("❯", fg("current") + "\x1b[1m") } else { (GLYPH, fg("tab")) };
    let glyph = if tab.current { style.clone() } else { fg("pin") };
    format!(" {glyph}{mark}\x1b[0m {style}{}\x1b[0m", fit(&tab.name, width.saturating_sub(3)))
}

/// Whether tab `id` is the dashboard.
pub fn is(tabs: &[Tab], id: &str) -> bool {
    tabs.iter().any(|t| t.dash && t.id == id)
}

/// The first screen row a dragged group's ghost may take (ghost/group.rs): the blank one under the pinned rows, 0 when there are none
/// (the top then is the header's own blank row, as it was).
pub fn below(tabs: &[Tab]) -> usize {
    match tabs.iter().filter(|t| t.dash).count() {
        0 => 0,
        n => 2 + n,
    }
}

/// `rows` with the dashboard's row and the agents block's lines blank, for the drag code (ghost/tab.rs, ghost/group.rs): they are no tab to pick up, none to
/// drop after, and a group dragged past them finds the top as it was.
pub fn unpin(tabs: &[Tab], rows: &[Row]) -> Vec<Row> {
    rows.iter().map(|r| match r {
        Row::Tab(id) if is(tabs, id) => Row::Nothing,
        Row::Agent(_) => Row::Nothing, // the agents block (block.rs) is no drop target either
        r => r.clone(),
    }).collect()
}

#[cfg(test)]
mod tests;
