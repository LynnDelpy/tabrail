//! look story 7: the scroll markers (draw/view/marker.rs) end in the mark when a row they cover is a chat that needs the user, or a folded header that hides one.
use super::{chat, draw, plain};
use crate::draw::{attention::PASSES, fg, Screen};
use crate::model::Tab;

pub(super) const TREE: &str = "g1 #4f4821 ✚\ng2 #2a383b ✚\ng3 #5e3f53 ✚\n";

/// The two lines of the markers (none where the list is cut at no end), as they show.
pub(super) fn markers(s: &Screen) -> Vec<String> {
    s.lines.iter().filter(|l| plain(l).contains(" more")).map(|l| plain(l)).collect()
}

/// g2's twelve tabs between `first` in g1 above them and `last` in g3 below: the tabs a marker may hide.
pub(super) fn world(first: Tab, last: Tab) -> Vec<Tab> {
    let mut all: Vec<Tab> = (2..=13).map(|i| chat(i, "g2", "idle", i == 13)).collect();
    all.insert(0, first);
    all.push(last);
    all
}

pub(super) fn at_g1(state: &str) -> Tab {
    chat(1, "g1", state, false)
}

pub(super) fn at_g3(state: &str) -> Tab {
    chat(14, "g3", state, false)
}

#[test]
fn a_marker_ends_in_the_mark_where_a_row_it_covers_needs_the_user_and_not_otherwise() {
    let (up, calls) = draw(&world(at_g1("waiting"), at_g3("idle")), TREE, &[], (26, 9), 99, false);
    let m = markers(&up);
    assert_eq!((m.len(), calls), (1, 1), "the end of the list: ▲ only, the file read once: {m:?}");
    let passes = |height| { let before = PASSES.with(std::cell::Cell::get); draw(&world(at_g1("idle"), at_g3("idle")), TREE, &[], (26, height), 0, false); PASSES.with(std::cell::Cell::get) - before };
    assert_eq!((passes(9), passes(60)), (1, 0), "a marker asks for the pass over the tabs, a list that fits does not");
    assert!(m[0].starts_with(" ▲ ") && m[0].ends_with('●') && up.lines.iter().any(|l| l.contains(&format!("{}●", fg("wait")))), "{m:?}");
    let (down, _) = draw(&world(at_g1("waiting"), at_g3("idle")), TREE, &[], (26, 9), 0, false);
    assert!(markers(&down).len() == 1 && markers(&down).iter().all(|l| l.starts_with(" ▼ ") && !l.contains('●')), "▼ covers rows after the waiting one: {:?}", markers(&down));
    let (idle, calls) = draw(&world(at_g1("idle"), at_g3("idle")), TREE, &[], (26, 9), 99, false);
    assert_eq!((markers(&idle)[0].ends_with('●'), calls), (false, 0), "an idle chat above marks nothing and reads no file");
}

#[test]
fn the_row_a_marker_stands_on_counts_and_the_shown_tabs_chat_does_not() {
    let (s, _) = draw(&world(at_g1("waiting"), at_g3("idle")), TREE, &[], (26, 9), 1, false);
    assert!(markers(&s)[0].ends_with('●'), "the header of g1 and the waiting tab are above the window: {:?}", markers(&s));
    let (s, calls) = draw(&world(chat(1, "g1", "waiting", true), at_g3("idle")), TREE, &[], (26, 9), 99, false);
    assert_eq!((markers(&s)[0].ends_with('●'), calls), (false, 0), "the shown tab's chat is in front of the user");
}

#[test]
fn a_folded_header_out_of_view_counts_with_what_it_hides_and_one_chat_marks_one_line() {
    let (all, marked) = (world(at_g1("waiting"), at_g3("idle")), |s: &Screen| s.lines.iter().filter(|l| plain(l).contains('●')).count());
    for (at, header_in_view) in [(0, true), (1, false), (99, false)] {
        let (s, calls) = draw(&all, TREE, &["g1"], (26, 9), at, false);
        let on_header = plain(&s.lines[1]).starts_with("▸ g1") && plain(&s.lines[1]).contains('●');
        assert_eq!((marked(&s), on_header, calls), (1, header_in_view, 1), "at {at}: the header in view or the ▲ marker, never both: {:?}", s.lines.iter().map(|l| plain(l)).collect::<Vec<_>>());
    }
}

#[test]
fn a_chat_below_the_window_marks_the_down_marker_and_a_marker_too_narrow_for_it_is_drawn_as_before() {
    let (all, plain_all) = (world(at_g1("idle"), at_g3("waiting")), world(at_g1("idle"), at_g3("idle")));
    let (s, calls) = draw(&all, TREE, &[], (26, 9), 0, false);
    let m = markers(&s);
    assert_eq!((m.len(), calls), (1, 1), "the top of the list: ▼ only: {m:?}");
    assert!(m[0].starts_with(" ▼ ") && m[0].ends_with('●'), "{m:?}");
    let (s, _) = draw(&all, TREE, &[], (26, 9), 99, false);
    assert!(markers(&s)[0].starts_with(" ▲ ") && !markers(&s)[0].ends_with('●') && s.lines.iter().any(|l| plain(l).contains("t14")), "the end: the chat is on a row, the ▲ marker plain: {:?}", markers(&s));
    let line = |all: &[Tab], width| draw(all, TREE, &[], (width, 9), 0, false).0.lines.into_iter().find(|l| plain(l).contains(" more")).unwrap();
    let text = plain(&line(&plain_all, 40)).chars().count(); // " ▼ N more"
    assert_eq!(line(&all, text + 2), line(&plain_all, text + 2), "no room for a space, the mark and a blank: as before");
    assert!(plain(&line(&all, text + 3)).ends_with('●'));
}
