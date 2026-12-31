//! look story 7: what the mark costs and where it is not drawn: the settings file asked once at most and never where nothing is folded and nothing scrolled,
//! the shapes, a header too narrow.
use super::{chat, draw, plain, TREE};
use crate::draw::attention::PASSES;
use crate::{draw::{fg, screen, tree::Lead, view::Scroll}, groups::read, head, timer::Timers};

#[test]
fn the_shapes_setting_picks_the_glyph_and_the_colour_stays() {
    let (s, calls) = draw(&[chat(1, "g1", "waiting", false), chat(2, "g2", "idle", true)], TREE, &["g1"], (26, 12), 0, true);
    assert!(s.lines[1].contains(&format!("{} ◆", fg("wait"))) && !plain(&s.lines[1]).contains('●') && calls == 1, "{:?}", s.lines[1]);
}

#[test]
fn nothing_folded_and_nothing_scrolled_makes_no_pass_over_the_tabs_and_asks_for_no_file() {
    let all = [chat(1, "g1", "waiting", false), chat(2, "g2", "waiting", true)];
    let before = PASSES.with(std::cell::Cell::get);
    let (s, calls) = draw(&all, TREE, &[], (26, 12), 0, true); // with the shapes on: a mark drawn would be a ◆ the dots' draw lacks
    let dots = screen(&all, &read(TREE), &Default::default(), &Timers::parse(""), "", (26, 12), 1000, Scroll::default());
    assert_eq!((calls, PASSES.with(std::cell::Cell::get) - before, s.lines == dots.lines), (0, 0, true), "chats that wait, no fold, no scroll: nothing asked, nothing drawn");
}

#[test]
fn a_header_too_narrow_for_the_mark_is_drawn_as_before() {
    let all = [chat(1, "Abcdefghijkl", "waiting", false), chat(2, "g2", "idle", true)];
    let tree = "Abcdefghijkl #4f4821 ✚\ng2 #2a383b ✚\n";
    for (width, marked) in [(16, false), (17, true)] { // "▸ " and 8 of the name, the mark's 2, the ▷ and the +
        let (s, calls) = draw(&all, tree, &["Abcdefghijkl"], (width, 12), 0, false);
        let before = head::row(&read(tree)[0], &Lead::default(), true, 1, None, width).0;
        assert_eq!((s.lines[1] == before, plain(&s.lines[1]).contains('●'), calls), (!marked, marked, 1), "width {width} (the file is asked, the line drops the mark): {:?}", plain(&s.lines[1]));
    }
}

#[test]
fn the_pass_over_the_tabs_is_made_for_a_fold_and_only_then_and_once() {
    let all = [chat(1, "g1", "waiting", false), chat(2, "g2", "idle", true)];
    let passes = |folded: &[&str], size| { let before = PASSES.with(std::cell::Cell::get); draw(&all, TREE, folded, size, 0, false); PASSES.with(std::cell::Cell::get) - before };
    assert_eq!((passes(&[], (26, 12)), passes(&["g1"], (26, 12)), passes(&["g1", "g2"], (26, 12))), (0, 1, 1), "no fold and no scroll: no pass; a fold: one, whatever the number of folded headers");
}
