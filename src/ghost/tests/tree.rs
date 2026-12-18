//! ghost/group.rs, ghost/level.rs and drag/group.rs: the story's matrix on screens draw.rs builds --
//! the folded-header ghost with the receiving group's guides, the levels a row offers, what the
//! pointer's column picks among them and what the release sends. Biel's own row is the row right
//! under Winterthur, folded here as in the user's tree.
use super::{frame, text, P};
use crate::draw::{tree::colour, Row};
use crate::drag::{left, Drag};
use crate::frame::Frame;
use crate::ghost::{place, screen};
use crate::head;
use crate::input::Click;

/// Group `src` pressed on its header row, the pointer moved over `path` (a row and a column, the
/// ghost drawn after each) and let go on the last: the lines last drawn and the release's commands.
fn drag(f: &Frame, src: &str, path: &[(usize, usize)]) -> (Vec<String>, Vec<String>) {
    let from = f.screen.rows.iter().position(|r| matches!(r, Row::Group(g, ..) if g == src)).unwrap();
    let what = f.screen.rows[from].clone();
    let mut d = Some(Drag { row: from, col: 5, what, at: None, x: 5, spot: None });
    let mut lines = f.screen.lines.clone();
    for &(y, x) in path {
        d.as_mut().unwrap().to(y, x);
        lines = screen(f, d.as_mut().unwrap()).map_or(f.screen.lines.clone(), |s| s.0);
    }
    let (y, x) = *path.last().unwrap_or(&(from, 5));
    place(f, d.as_mut().unwrap()); // the release's row and column, as turn.rs has it
    let click = Click { right: false, release: true, motion: false, col: x, row: y, with_in: false };
    let sent = left(&click, f.screen.rows.get(y), &f.tabs, &f.groups, &f.folded, &P, &mut d);
    assert!(d.is_none(), "the release ends the drag");
    (lines, sent)
}

fn cmd(src: &str, parent: &str, before: &str) -> Vec<String> {
    vec![format!("run-shell -b ' place \"{src}\" \"{parent}\" \"{before}\"'")] // P's grouper is empty
}

#[test]
fn into_the_folded_group_above_or_after_it_by_the_column() {
    let f = frame(&["Winterthur"]); // Winterthur's header row 6, Biel's 7, Köniz's 9
    assert_eq!(text(&f.screen.lines[5]), "├ ▸ Winterthur  1 tab");
    // right of Winterthur's child arrow (column 4, counted from 0): into it, last, its header lit
    let (lines, sent) = drag(&f, "Biel", &[(13, 5), (7, 6)]);
    assert_eq!(text(&lines[6]), "│ └ ▸ Biel  1 tab");
    assert!(!lines[6].contains(head::START) && !lines[6].contains('+'), "a ghost has no ▷ or + to click: {:?}", lines[6]);
    assert!(lines[5].contains(&colour("#415960", 48)) && !lines[1].contains(&colour("#4f4821", 48)), "{:?}", lines[5]);
    assert_eq!(sent, cmd("Biel", "Winterthur", ""));
    // left of it: Kunden's level, before Köniz -- where Biel is, so nothing runs; only Kunden lit
    let (lines, sent) = drag(&f, "Biel", &[(13, 5), (7, 3)]);
    assert_eq!(text(&lines[6]), "├ ▸ Biel  1 tab");
    assert!(lines[1].contains(&colour("#4f4821", 48)) && !lines[5].contains(&colour("#415960", 48)), "{:?}", lines[1]);
    assert!(sent.is_empty(), "its own place: the writer is not run");
}

#[test]
fn out_to_top_level_or_one_level_by_the_column() {
    let f = frame(&[]); // Kunden > EDK, Winterthur, Biel, Köniz > New, Bern, Zug; then 4tw
    // Biel let go under the end of Kunden's tree (Zug's tab, row 15 without Biel's two rows)
    for (x, ghost, want) in [(1, "▸ Biel  1 tab", cmd("Biel", "", "4tw")),
                             (3, "└ ▸ Biel  1 tab", cmd("Biel", "Kunden", "")),
                             (5, "  └ ▸ Biel  1 tab", cmd("Biel", "Zug", ""))] {
        let (lines, sent) = drag(&f, "Biel", &[(16, x)]);
        assert_eq!((text(&lines[15]), sent), (ghost.into(), want), "column {x}");
    }
    // New let go under Bern's tab (row 14 without New's two rows): out to Kunden, before Zug
    let (lines, sent) = drag(&f, "New", &[(14, 3)]);
    assert_eq!((text(&lines[13]), sent), ("├ ▸ New  1 tab".into(), cmd("New", "Kunden", "Zug")));
}

#[test]
fn first_at_the_top_blank_row_last_before_default_and_a_whole_tree() {
    let f = frame(&[]);
    assert_eq!(drag(&f, "Biel", &[(1, 1)]).1, cmd("Biel", "", "Kunden")); // the first line of the file
    assert_eq!(drag(&f, "Biel", &[(1, 9)]).1, cmd("Biel", "", "Kunden")); // one level: the column does nothing
    // Kunden to the blank row above Default's header, and onto that header: last at top level,
    // after 4tw's tree; 4tw, already the last, sends nothing from there
    let (lines, sent) = drag(&f, "Kunden", &[(4, 1)]);
    assert_eq!((text(&lines[3]), sent), ("▸ Kunden  8 tabs".into(), cmd("Kunden", "", "")));
    assert_eq!(drag(&f, "Kunden", &[(5, 1)]).1, cmd("Kunden", "", ""));
    assert!(drag(&f, "4tw", &[(18, 1)]).1.is_empty(), "4tw is last at top level already");
    // Köniz with New and Bern after Zug: six rows leave, the ghost counts their three tabs
    let (lines, sent) = drag(&f, "Köniz", &[(12, 3)]);
    assert_eq!((text(&lines[11]), sent), ("└ ▸ Köniz  3 tabs".into(), cmd("Köniz", "Kunden", "")));
    assert!(!lines.iter().any(|l| text(l).ends_with("New") || text(l).ends_with(" n")), "its tree is gone");
}

#[test]
fn no_level_keeps_the_ghost_and_default_never_moves() {
    let f = frame(&[]);
    // Default's header and its tab offer none: the ghost stays where it stood, the release sends that
    let (lines, sent) = drag(&f, "Biel", &[(16, 3), (21, 3), (22, 3)]);
    assert_eq!((text(&lines[15]), sent), ("└ ▸ Biel  1 tab".into(), cmd("Biel", "Kunden", "")));
    // between EDK's two tabs, and under an unfolded header with tabs of its own: none either
    let (lines, sent) = drag(&f, "Biel", &[(16, 3), (5, 3), (4, 3)]);
    assert_eq!((text(&lines[15]), sent), ("└ ▸ Biel  1 tab".into(), cmd("Biel", "Kunden", "")));
    assert!(drag(&f, "Default", &[(3, 3)]).1.is_empty(), "Default never moves");
    assert!(screen(&f, &mut Drag { row: 22, col: 5, what: f.screen.rows[22].clone(), at: Some(3), x: 3, spot: None })
            .is_none(), "and shows no ghost");
}

mod level;
