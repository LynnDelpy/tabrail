//! backup/turn.rs: the keys and presses routed to the list or to the open page, the page closed, the page that scrolls, the grown panel's back mark.
use super::super::{open::Open, parse::parse, select::Select, source::Source, Panel};
use crate::input::{go::Dir, keys::Key, Click};
use crate::shown::Shown;

pub(super) const NOW: i64 = 10_000;

pub(super) fn plain(line: &str) -> String {
    let (mut out, mut chars) = (String::new(), line.chars());
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for e in chars.by_ref() {
                if e == 'm' { break }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Backup `a` (failed) with `n` items, `ns-01` the oldest, and backup `b` (ok) with none.
pub(super) fn text(n: usize) -> String {
    let items: String = (1..=n).map(|i| format!("item\tj{i:02}\tns-{i:02}\ta\tfailed\t{}\t\tnote {i}\n", 1000 + i)).collect();
    format!("backup\ta\tbackup-a\tdaily\tfailed\t5000\nbackup\tb\tbackup-b\tdaily\tok\t6000\n{items}")
}

pub(super) fn panel(text: &str) -> Panel {
    let mut p = Panel { view: Shown::new("$1", "@1"), pane: "%1".into(), bar: 0, source: Source::new(), select: Select::new(true), open: None,
                        shown: Vec::new(), drawn: (0, 0) };
    let (rows, stats) = parse(text);
    p.source.table.update(rows, stats, true);
    p
}

pub(super) fn press(row: usize) -> Click {
    Click { right: false, release: false, motion: false, col: 3, row, with_in: false }
}

pub(super) fn lines(p: &mut Panel, size: (usize, usize, bool)) -> Vec<String> {
    p.lines(size, NOW).iter().map(|l| plain(l)).collect()
}

#[test]
fn enter_opens_the_page_and_the_keys_and_moves_typed_behind_it_are_dropped_but_the_focus_is_not() {
    let mut p = panel(&text(3));
    p.route(vec![Key::Enter, Key::Down, Key::ArrowUp, Key::Out], Vec::new());
    assert_eq!(p.open.as_ref().map(|o| o.id.as_str()), Some("a"));
    assert_eq!((p.select.at, p.select.toward, p.select.has), (0, None, false));
}

#[test]
fn back_hands_the_keys_behind_it_and_the_focus_to_the_list_and_drops_the_presses_of_that_turn() {
    let mut p = panel(&text(3));
    p.route(vec![Key::Enter], Vec::new());
    lines(&mut p, (60, 10, false));
    p.route(vec![Key::Out, Key::Left, Key::Down], vec![press(2)]);
    assert!(p.open.is_none());
    assert_eq!((p.select.at, p.select.has), (1, false), "the list took the Down, not the press (it would have selected the first row), and the Out the page had");
}

#[test]
fn a_move_of_the_keyboard_the_page_asked_for_before_its_way_back_is_not_lost() {
    let mut p = panel(&text(3));
    p.route(vec![Key::Enter], Vec::new());
    p.route(vec![Key::ArrowUp, Key::Left], Vec::new());
    assert_eq!((p.open.is_none(), p.select.toward), (true, Some(Dir::Up)));
}

#[test]
fn a_page_is_a_page_of_its_own_whatever_the_list_was_doing() {
    let mut p = panel(&text(3));
    p.open = Some(Open::new("a".into(), true));
    let l = lines(&mut p, (60, 8, false));
    assert!(l[0].starts_with("  ✗ backup-a") && l[1].starts_with("❯ ✗ ns-01"), "{l:?}");
}
