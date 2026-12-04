//! ghost/level.rs: what the pointer's column picks across a row's levels (the matrix's column ranges
//! and tree-layout.md's Ghost blocks, counted from 0), and the spots where the list drawn and the
//! groups file disagree -- a group of the file that holds no tab and no timer is drawn nowhere
//! (draw.rs), so the row below the ghost is not always its neighbour in the file.
use super::super::{frame, frame_of, text, TREE};
use super::{cmd, drag};
use crate::drag::Drag;
use crate::draw::{tree::Lead, Row};
use crate::ghost::{screen, Spot};
use crate::{groups, head};

#[test]
fn the_column_picks_the_deepest_level_at_or_left_of_it_else_the_shallowest() {
    let f = frame(&["Winterthur"]); // Biel's own row (7) offers Kunden's level and Winterthur's child's
    for x in 1..=4 {
        let (lines, sent) = drag(&f, "Biel", &[(13, 5), (7, x)]); // columns 0 to 3: Kunden's level
        assert_eq!(text(&lines[6]), "├ ▸ Biel  1 tab", "column {x}");
        assert!(sent.is_empty(), "column {x}: right after Winterthur is where Biel is");
    }
    for x in [5, 6, 20] { // column 4, where Winterthur's child's arrow stands, and right of it
        let (lines, sent) = drag(&f, "Biel", &[(13, 5), (7, x)]);
        assert_eq!((text(&lines[6]), sent), ("│ └ ▸ Biel  1 tab".into(), cmd("Biel", "Winterthur", "")), "{x}");
        assert!(lines[6].contains("\x1b[7m"), "the ghost in reverse video: {:?}", lines[6]);
    }
}

#[test]
fn after_the_group_above_at_its_parent_s_level_moves_the_group_too() {
    let f = frame(&["Winterthur"]); // EDK's three rows gone: Winterthur's header 3, Biel's 4
    let (lines, sent) = drag(&f, "EDK", &[(4, 3)]);
    assert_eq!((text(&lines[3]), sent), ("├ ▸ EDK  2 tabs".into(), cmd("EDK", "Kunden", "Biel")));
}

#[test]
fn its_own_place_is_the_one_the_list_draws_not_the_one_the_file_holds() {
    let f = frame_of(&TREE.replace("  Biel", "  Chur #1 ✚\n  Biel"), &[]); // Chur: no tab, so not drawn
    assert!(!f.screen.lines.iter().any(|l| text(l).ends_with("Chur")), "Chur is drawn nowhere");
    // Winterthur away and back onto its own row: Biel follows it on screen, Chur in the file
    assert!(drag(&f, "Winterthur", &[(10, 3), (6, 3)]).1.is_empty(), "its own place: the writer is not run");
}

#[test]
fn the_only_tree_drawn_let_go_at_the_top_blank_row_stays_where_it_is() {
    // Chur above Kunden and Bad below it, neither drawn: with Kunden's tree off the list only Default
    // is left, so the top blank row is Kunden's own place -- and must not send it past Bad, to the end
    let tree = TREE.replace("4tw #2a383b ●", "Bad #1 ✚").replace("Kunden", "Chur #2a383b ●\nKunden");
    let f = frame_of(&tree, &[]);
    let (lines, sent) = drag(&f, "Kunden", &[(1, 1)]);
    assert_eq!(text(&lines[0]), "▸ Kunden  8 tabs");
    assert!(sent.is_empty(), "its own place on screen: Chur and Bad keep their lines");
}

#[test]
fn past_the_list_s_last_row_offers_no_level_so_the_ghost_keeps_its_place() {
    let f = frame(&[]);
    let past = f.screen.rows.len() - 2; // Biel's two rows gone: one row below the list, under Default
    let (lines, sent) = drag(&f, "Biel", &[(16, 3), (past, 1)]);
    assert_eq!((text(&lines[15]), sent), ("└ ▸ Biel  1 tab".into(), cmd("Biel", "Kunden", "")));
}

#[test]
fn a_kept_spot_whose_group_is_drawn_no_more_falls_back_to_its_own_place() {
    let f = frame_of(&TREE.replace("4tw #2a383b ●", "Chur #2a383b ●"), &[]);
    let h = f.screen.rows.iter().position(|r| matches!(r, Row::Tab(id) if id == "@10")).unwrap();
    // Default's tab offers no level, and Chur, picked while it was still drawn, has left the frame
    let mut d = Drag { row: 8, col: 5, what: Row::Group("Biel".into(), None, None), at: Some(h - 2), x: 3,
                       spot: Some(Spot::Tree(None, Some("Chur".into()))) };
    assert!(screen(&f, &mut d).is_some());
    assert_eq!(d.spot, Some(Spot::Tree(Some("Kunden".into()), Some("Köniz".into()))));
}

#[test]
fn a_ghost_header_blanks_the_plus_and_the_start_and_keeps_their_columns() {
    let f = frame(&[]);
    let g = &f.groups[groups::find(&f.groups, "Biel").unwrap()];
    for time in [Some(("⏸ 31m".to_string(), "dim")), None] { // with a time head.rs draws no ▷, without one both
        let line = head::row(g, &Lead::default(), true, 1, time.clone(), 32).0;
        let ghost = head::ghost(&line, "Biel", time.is_some());
        assert!(line.contains('+') && !ghost.contains('+') && !ghost.contains(head::START), "{ghost:?}");
        assert_eq!(ghost.chars().count(), line.chars().count(), "the name and the count keep their columns");
    }
}

#[test]
fn a_name_tmux_s_command_strings_cannot_carry_shows_no_ghost_at_all() {
    // K'niz is drawn, holding New and Bern, but clean() changes its name: as for Default, a drag of it
    // has no drop to promise, so it shows no ghost either
    let f = frame_of(&TREE.replace("  Köniz #402f42 ✚", "  K'niz #402f42 ✚"), &[]);
    let mut d = Drag { row: 10, col: 5, what: Row::Group("K'niz".into(), None, None), at: Some(10), x: 3, spot: None };
    assert!(screen(&f, &mut d).is_none());
}

