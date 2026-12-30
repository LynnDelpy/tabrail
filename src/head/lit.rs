//! A lit header (head.rs): what a dragged tab's ghost does to the header of the group it would join (ghost/tab.rs, ghost/group.rs).
use super::band;
use crate::draw::{fg, rgb, tree::colour};

/// A header `row` drew for a group of `tint`, lit: a dragged tab would land in that group (ghost.rs).
/// Its band in its guides' colour (tree.rs), brighter than the tint, dim for a group without one; all
/// on it in `dark` (#1e1e2e in Mocha): the name, the time, the count, the ▷ and the +.
pub fn lit(line: &str, tint: &str) -> String {
    lit_in(line, tint, &fg("text"), &rgb(38, &crate::draw::hex("dark")))
}

/// `lit` with the escapes of the row's text colour and of `dark`: each further colour of the row, hex (`38;2;R;G;B`) or the terminal theme's (`38;5;N`), becomes `dark`.
pub(super) fn lit_in(line: &str, tint: &str, text: &str, dark: &str) -> String {
    let start = format!("{}{text}\x1b[1m", band(tint)); // at the fold arrow, after the guides
    let Some(at) = line.find(&start) else { return line.into() };
    let mut parts = line[at + start.len()..].split("\x1b[38;"); // each further colour, up to its m
    let rest = parts.next().unwrap_or_default().to_string();
    let rest = parts.fold(rest, |r, p| r + dark + p.split_once('m').map_or("", |(_, after)| after));
    format!("{}{}{dark}\x1b[1m{rest}", &line[..at], colour(tint, 48))
}
