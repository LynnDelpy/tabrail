//! backup/open.rs: the page's keys on its items, the way back and what comes behind it, Esc's rule.
use super::{esc, Open, ESC};
use crate::backup::{parse::parse, rows::{Row, Table}};
use crate::input::{go::Dir, keys::Key, Click};

const TEXT: &str = "backup\ta\tn\tr\tfailed\t100\nitem\ti1\tns-a/data\ta\tfailed\t90\thttps://boards.example/i1\tjob x failed\nitem\ti2\tns-b/data\ta\tlate\t80\t\tno success for 40 h\nitem\ti3\tns-c/logs\ta\tlate\t70\n";

fn table() -> Table {
    let (rows, stats) = parse(TEXT);
    let mut t = Table::default();
    t.update(rows, stats, true);
    t
}

/// The page of `a` with its items followed in 5 rows: failed i1, then late i3 (older) and i2.
fn page(t: &Table) -> (Open, Vec<&Row>) {
    let (mut o, items) = (Open::new("a".into(), true), t.items("a"));
    o.page.follow(&items, 5);
    (o, items)
}

#[test]
fn j_and_k_move_among_the_items_and_enter_says_the_items_note_and_url() {
    let t = table();
    let (mut o, items) = page(&t);
    assert_eq!(o.input(vec![Key::Enter], &items), None);
    assert_eq!(o.page.text.as_deref(), Some("job x failed · https://boards.example/i1"));
    o.input(vec![Key::Down, Key::Down, Key::Enter], &items);
    assert_eq!((o.page.at, o.page.text.as_deref()), (2, Some("no success for 40 h")), "the note alone where there is no URL");
    o.input(vec![Key::Up], &items);
    assert_eq!((o.page.at, o.page.text.as_deref()), (1, None), "a move takes the text off");
}

#[test]
fn left_and_esc_are_the_way_back_and_the_keys_behind_it_are_handed_on() {
    let t = table();
    for back in [Key::Left, ESC] {
        let (mut o, items) = page(&t);
        let behind = o.input(vec![Key::Down, back, Key::Down, Key::Enter], &items);
        assert_eq!((behind, o.page.at), (Some(vec![Key::Down, Key::Enter]), 1), "{back:?}: the key before it was the page's, those after the list's");
    }
}

#[test]
fn an_arrow_off_the_first_or_last_item_moves_the_keyboard_to_the_panel_that_way() {
    let t = table();
    let (mut o, items) = page(&t);
    o.input(vec![Key::ArrowUp], &items);
    assert_eq!(o.page.toward.take(), Some(Dir::Up), "the first item: the panel above");
    o.input(vec![Key::ArrowDown, Key::ArrowDown, Key::ArrowDown], &items);
    assert_eq!((o.page.at, o.page.toward.take()), (2, Some(Dir::Down)), "two steps within the page, the third off the last item");
    o.input(vec![Key::Right], &items);
    assert_eq!(o.page.toward.take(), Some(Dir::Right));
}

#[test]
fn the_focus_in_and_out_reach_the_page_and_a_press_selects_an_item() {
    let t = table();
    let (mut o, items) = page(&t);
    o.input(vec![Key::Out], &items);
    assert!(!o.page.has);
    o.input(vec![Key::In], &items);
    assert!(o.page.has);
    let press = Click { right: false, release: false, motion: false, col: 3, row: 3, with_in: false };
    o.page.press(&[press], &items, 0);
    assert_eq!(o.page.at, 1, "screen row 3: the title row is 1, the first item 2");
}

#[test]
fn esc_is_the_pages_way_back_only_while_a_page_is_open_and_the_panel_is_not_grown() {
    let mut keys = [Key::Down, Key::Esc];
    esc(&mut keys, true, false);
    assert_eq!(keys, [Key::Down, ESC]);
    let mut keys = [Key::Esc];
    esc(&mut keys, true, true);
    assert_eq!(keys, [Key::Esc], "grown: the page's own, grown.rs gives the page back");
    esc(&mut keys, false, false);
    assert_eq!(keys, [Key::Esc], "no page open: left to grown.rs");
}
