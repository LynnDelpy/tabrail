//! draw/block.rs: its lines are rows the clicks, the menus and the drag code read: the menu of an entry is its tab's, a heading's the empty space's.
use super::{block, chat};
use crate::draw::{pin::unpin, Row};
use crate::menu::{for_row, Place};
use crate::timer::Timers;
use std::collections::HashSet;

#[test]
fn the_menu_of_an_entrys_line_is_its_tabs_and_of_a_heading_or_more_the_empty_spaces() {
    let all = vec![chat(1, "api", "claude", ("waiting", "", "2;/r", "")), chat(2, "web", "claude", ("writing", "", "", ""))];
    let place = Place { pane: "%1", helper: "h", mover: "m", nester: "", namer: "n", timer: "", colourer: "", grouper: "" };
    let menu = |row: &Row| for_row(Some(row), &all, &HashSet::new(), &Timers::parse(""), &place);
    let (_, rows) = block(&all, 30);
    for (r, id) in rows.iter().zip(["-", "@1", "@1", "@2", "-"]) {
        let want = if id == "-" { menu(&Row::Nothing) } else { menu(&Row::Tab(id.into())) };
        assert_eq!(menu(r), want, "{id}");
    }
    assert!(menu(&rows[1]).contains("Rename") && menu(&rows[0]).contains("Settings"), "an entry has its tab's items, a heading the empty space's");
}

#[test]
fn the_drag_code_reads_an_entry_as_a_blank_row() {
    let rows = [Row::Agent("@1".into()), Row::Tab("@2".into()), Row::Nothing];
    assert!(matches!(unpin(&[], &rows).as_slice(), [Row::Nothing, Row::Tab(id), Row::Nothing] if id == "@2"));
}
