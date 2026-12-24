//! draw/pin.rs: the dashboard's row (glyph, name, no mark), what draws and counts without it, and `unpin`.
use super::{is, top, unpin};
use crate::draw::{screen, view::Scroll, Row};
use crate::drag::tab::drop;
use crate::ghost::Spot;
use crate::groups::read;
use crate::menu::{for_row, Place};
use crate::model::{tabs, Tab, FIELDS};
use crate::timer::Timers;
use std::collections::HashSet;

/// A tab as model.rs reads it: `dash` for `@dash`, `command` the program of its active pane, `current` whether it is shown.
fn tab(id: &str, name: &str, dash: bool, command: &str, current: bool) -> Tab {
    let mut f = vec![String::new(); FIELDS.len()];
    (f[0], f[2], f[3], f[4], f[6]) = (id.into(), name.into(), if current { "1" } else { "0" }.into(), "Default".into(), "1".into());
    (f[17], f[19], f[26]) = (command.into(), "0".into(), if dash { "1" } else { "" }.into());
    tabs(&[f.join("\t")]).remove(0)
}

/// `line` as it shows: escape sequences dropped.
fn plain(line: &str) -> String {
    let mut esc = false;
    line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect()
}

#[test]
fn the_dashboard_has_its_glyph_and_name_and_no_program_mark_even_with_a_program_active() {
    let d = tab("@3", "dashboard", true, "htop", false);
    assert_eq!((d.program.as_str(), d.group.as_str()), ("", ""), "no mark, no group");
    let (lines, rows) = top(&[d], 20);
    assert_eq!((plain(&lines[0]), plain(&lines[1])), (String::new(), format!(" ▦ dashboard{}", " ".repeat(8))), "padded to the width");
    assert!(matches!(rows.as_slice(), [Row::Nothing, Row::Nothing, Row::Tab(id)] if id == "@3"));
}

#[test]
fn it_is_its_glyph_and_colour_until_it_is_the_current_tab() {
    let (idle, now) = (top(&[tab("@3", "dashboard", true, "", false)], 20).0, top(&[tab("@3", "dashboard", true, "", true)], 20).0);
    assert!(plain(&idle[1]).starts_with(" ▦ dashboard") && idle[1].contains("\x1b[38;2;148;226;213m"), "{:?}", idle[1]);
    assert!(plain(&now[1]).starts_with(" ❯ dashboard") && now[1].contains("\x1b[38;2;180;190;254m") && !now[1].contains('▦'), "{:?}", now[1]);
    assert!(top(&[tab("@3", "x", true, "", false)], 2).0.iter().all(|l| plain(l).chars().count() <= 2), "never wider than the pane");
}

#[test]
fn a_tab_called_dashboard_without_the_option_is_an_ordinary_tab() {
    let (lines, rows) = top(&[tab("@3", "dashboard", false, "", false)], 20);
    assert!(lines.len() == 1 && rows.len() == 2, "no row of its own");
    let (groups, now) = (read("Work #4f4821 ✚\n"), vec![tab("@3", "dashboard", false, "", false)]);
    let s = screen(&now, &groups, &Default::default(), &Timers::parse(""), "", (20, 10), 0, Scroll::default());
    assert!(s.rows.iter().any(|r| matches!(r, Row::Group(g, ..) if g == "Default")), "drawn in Default");
    assert!(s.lines.iter().any(|l| plain(l).contains("dashboard")));
}

#[test]
fn the_dashboard_alone_in_default_draws_no_default_and_counts_for_no_group() {
    let (groups, ts) = (read("Work #4f4821 ✚\n"), vec![tab("@3", "dashboard", true, "", false)]);
    let s = screen(&ts, &groups, &Default::default(), &Timers::parse(""), "", (20, 10), 0, Scroll::default());
    assert!(s.rows.iter().all(|r| !matches!(r, Row::Group(..))), "no header for it");
    assert!(matches!(s.rows.get(2), Some(Row::Tab(id)) if id == "@3"));
    let both = [tab("@3", "dashboard", true, "", false), tab("@4", "one", false, "", false)];
    let s = screen(&both, &groups, &Default::default(), &Timers::parse(""), "", (20, 10), 0, Scroll::default());
    let shown: Vec<String> = s.lines.iter().map(|l| plain(l)).collect();
    assert!(shown[3].contains("Default") && shown[4].contains("one"), "Default's header and its one tab under the dashboard's row: {shown:?}");
}

#[test]
fn unpin_blanks_only_the_dashboards_row() {
    let ts = [tab("@3", "dashboard", true, "", false), tab("@4", "one", false, "", false)];
    let rows = vec![Row::Nothing, Row::Tab("@3".into()), Row::Tab("@4".into()), Row::Group("Default".into(), None, None)];
    let out = unpin(&ts, &rows);
    assert!(matches!(out.as_slice(), [Row::Nothing, Row::Nothing, Row::Tab(id), Row::Group(..)] if id == "@4"));
    assert!(is(&ts, "@3") && !is(&ts, "@4") && !is(&ts, "@9"));
}

#[test]
fn its_menu_offers_close_only_and_an_ordinary_tab_keeps_all_of_its_items() {
    let ts = [tab("@3", "dashboard", true, "", false), tab("@4", "one", false, "", false)];
    let place = Place { pane: "%1", helper: "h", mover: "m", nester: "", namer: "n", timer: "", colourer: "", grouper: "" };
    let menu = |id: &str| for_row(Some(&Row::Tab(id.into())), &ts, &HashSet::new(), &Timers::parse(""), &place);
    let (dash, plain_tab) = (menu("@3"), menu("@4"));
    assert!(dash.contains("Close x") && dash.contains("tabrail-tmux close @3"), "{dash}");
    assert!(["New tab", "Rename", "Duplicate", "Move to group", "New group"].iter().all(|item| !dash.contains(item)), "{dash}");
    assert!(["New tab", "Rename", "Duplicate", "Move to group", "Close x"].iter().all(|item| plain_tab.contains(item)), "{plain_tab}");
}

#[test]
fn it_is_drawn_while_default_is_folded_and_the_drop_code_refuses_it_as_source_and_as_target() {
    let (groups, ts) = (read("Work #4f4821 ✚\n"), [tab("@3", "dashboard", true, "", false), tab("@4", "one", false, "", false)]);
    let folded: HashSet<String> = ["Default".to_string()].into();
    let s = screen(&ts, &groups, &folded, &Timers::parse(""), "", (20, 10), 0, Scroll::default());
    assert!(matches!(s.rows.get(2), Some(Row::Tab(id)) if id == "@3"), "the pinned row is no part of Default's fold");
    assert!(drop("@3", Some(&Spot::First("Default".into())), &ts).is_empty(), "never moved");
    assert!(drop("@4", Some(&Spot::After("@3".into())), &ts).is_empty(), "nothing drops after it");
    assert!(!drop("@4", Some(&Spot::First("Work".into())), &ts).is_empty(), "an ordinary drop to another group still sends");
}

mod panels;
