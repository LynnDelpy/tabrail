//! backup/turn.rs: what a page of items draws: the grown panel's back mark and a press under it, a page longer than the panel, a page whose backup a refresh took away.
use super::tests::{lines, panel, press, text};
use crate::backup::parse::parse;
use crate::input::keys::Key;

#[test]
fn a_press_in_the_grown_page_is_on_the_row_drawn_there_the_back_mark_takes_the_first_line() {
    let mut p = panel(&text(5));
    p.route(vec![Key::Enter], Vec::new());
    let l = lines(&mut p, (60, 12, true));
    assert_eq!((l[0].trim_end(), p.bar), ("◂ back   Esc", 1));
    p.route(Vec::new(), vec![press(4)]);
    assert_eq!(p.open.as_ref().map(|o| o.page.at), Some(1), "line 1 the back mark, 2 the backup's, 3 the first item, 4 the second");
}

#[test]
fn a_page_longer_than_the_panel_scrolls_with_the_selection_and_counts_what_has_no_room() {
    let mut p = panel(&text(12));
    p.route(vec![Key::Enter], Vec::new());
    lines(&mut p, (60, 8, false));
    p.route(vec![Key::Down; 11], Vec::new());
    let l = lines(&mut p, (60, 8, false));
    assert_eq!(l.len(), 8);
    assert!(l[6].starts_with("❯ ✗ ns-12") && !l.iter().any(|x| x.contains("ns-01")), "{l:?}");
    assert!(l[7].trim_end().ends_with("+6 more"), "{:?}", l[7]);
}

#[test]
fn a_refresh_that_takes_the_open_backup_away_closes_the_page_and_the_list_has_the_focus_the_page_had() {
    let mut p = panel(&text(3));
    p.route(vec![Key::Enter], Vec::new());
    p.route(vec![Key::Out], Vec::new());
    let (rows, stats) = parse("backup\tb\tbackup-b\tdaily\tok\t6000\n");
    p.source.table.update(rows, stats, true);
    let l = lines(&mut p, (60, 8, false));
    assert!(p.open.is_none() && !p.select.has, "closed, and not focused");
    assert!(l[0].starts_with("backup") && !l.iter().any(|x| x.contains('❯')), "the list, no pointer in a panel without the keyboard: {l:?}");
}
