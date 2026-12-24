//! The sidebar scrolled (draw/view.rs): a click, a fold, a menu, a dragged tab and a dragged group act on the row drawn on screen
//! at every offset, and a group whose tree is cut at an edge neither panics nor makes a list longer than the pane.
use super::{text, P, TABS, TREE};
use crate::draw::{self, view::Scroll, Row};
use crate::drag::{left, Drag};
use crate::frame::Frame;
use crate::input::Click;
use crate::{ghost, groups::read, menu::for_row, model, timer::Timers};
use std::collections::HashSet;

const H: usize = 12; // a room of 11 lines under the header: the list's 21 are cut at both ends

fn frame(at: usize) -> Frame {
    let tabs: Vec<_> = TABS.iter().enumerate().map(|(i, (name, group))| {
        let mut f = vec![String::new(); model::FIELDS.len()];
        (f[0], f[2], f[4], f[19]) = (format!("@{}", i + 1), name.to_string(), group.to_string(), "0".into());
        model::tabs(&[f.join("\t")]).remove(0)
    }).collect();
    let (groups, folded) = (read(TREE), HashSet::new());
    let screen = draw::screen(&tabs, &groups, &folded, &Timers::parse(""), "", (32, H), 0, Scroll { at, follow: false });
    Frame { tabs, groups, folded, screen, size: (32, H), now: 0, timers: Timers::parse(""), held: true }
}

fn click(row: usize, release: bool) -> Click {
    Click { right: false, release, motion: false, col: 5, row, with_in: false }
}

#[test]
fn a_click_a_fold_and_a_menu_act_on_the_row_drawn_there_at_every_offset() {
    for at in 0..=12 {
        let f = frame(at);
        for r in 1..H {
            let (row, line, mut d) = (f.screen.rows.get(r), text(&f.screen.lines[r - 1]), None);
            left(&click(r, false), row, &f.tabs, &f.groups, &f.folded, &P, &mut d);
            let sent = left(&click(r, true), row, &f.tabs, &f.groups, &f.folded, &P, &mut d);
            let menu = for_row(row, &f.tabs, &f.folded, &f.timers, &P);
            match row {
                Some(Row::Tab(id)) => {
                    let name = TABS[id[1..].parse::<usize>().unwrap() - 1].0;
                    assert!(line.ends_with(name) && menu.contains(&format!("#[align=centre] {name} ")), "{at}: {r} {line}");
                    assert_eq!(sent, [format!("select-window -t {id}")], "{at}: {r} {line}");
                }
                Some(Row::Group(g, ..)) => {
                    assert!(line.ends_with(g.as_str()) && menu.contains(&format!("#[align=centre] {g} ")), "{at}: {r} {line}");
                    assert!(sent[0].starts_with("set -g @sidebar_fold") && sent[0].contains(g.as_str()), "{at}: {r} {sent:?}");
                }
                _ => assert!(sent.is_empty() && menu.contains("] Tabs "), "{at}: {r} {line} {sent:?} {menu}"),
            }
        }
    }
}

#[test]
fn a_tab_dropped_on_a_row_lands_after_the_tab_drawn_above_it_at_every_offset() {
    let mut checked = 0;
    for at in 0..=12 {
        let f = frame(at);
        for (from, src) in f.screen.rows.iter().enumerate().filter_map(|(i, r)| match r { Row::Tab(id) if i < H => Some((i, id.clone())), _ => None }) {
            for y in (2..H).filter(|&y| y != from) {
                let mut d = Drag { row: from, col: 5, what: Row::Tab(src.clone()), at: None, x: 5, spot: None };
                d.to(y, 5);
                let shown = ghost::screen(&f, &mut d).map_or(f.screen.lines.clone(), |s| s.0);
                ghost::place(&f, &mut d);
                let sent = left(&click(y, true), f.screen.rows.get(y), &f.tabs, &f.groups, &f.folded, &P, &mut Some(d));
                let mut rows = f.screen.rows.clone();
                rows.remove(from); // the list without the dragged tab, as the ghost reads it
                assert_eq!(shown.len(), H, "{at}: {src} from {from} to {y}");
                if let (Some(Row::Tab(id)), false) = (rows.get(y - 1), sent.is_empty()) {
                    assert!(*id == src || sent.contains(&format!("move-window -a -s {src} -t {id}")), "{at}: {src} {from} to {y}: {sent:?}");
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 30, "{checked} drops checked");
}

#[test]
fn a_group_dragged_over_any_row_at_any_offset_never_panics_and_never_grows_the_list() {
    for at in 0..=12 {
        let f = frame(at);
        for from in (1..H).filter(|&r| matches!(&f.screen.rows[r], Row::Group(g, ..) if g != "Default")) {
            for (y, x) in (1..=H).flat_map(|y| (1..=14).map(move |x| (y, x))) {
                let mut d = Drag { row: from, col: 5, what: f.screen.rows[from].clone(), at: Some(y), x, spot: None };
                if let Some((lines, _)) = ghost::screen(&f, &mut d) {
                    assert_eq!(lines.len(), H, "{at}: {from} over {y},{x}");
                }
                ghost::place(&f, &mut d);
            }
        }
    }
}

#[test]
fn a_tree_cut_by_the_down_marker_keeps_the_marker_while_it_is_dragged() {
    let f = frame(0);
    let from = f.screen.rows.iter().position(|r| matches!(r, Row::Group(g, ..) if g == "Kunden")).unwrap();
    let mut d = Drag { row: from, col: 5, what: f.screen.rows[from].clone(), at: Some(5), x: 5, spot: None };
    let (lines, _) = ghost::place(&f, &mut d).unwrap();
    assert_eq!(lines.iter().filter(|l| text(l).contains('▼')).count(), 1, "{:?}", lines.iter().map(|l| text(l)).collect::<Vec<_>>());
}
