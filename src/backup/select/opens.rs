//! backup/select.rs: Enter on a row with items asks for its page (open.rs) and says nothing, on a row without says its note and URL as ever.
use super::Select;
use crate::backup::{parse::parse, rows::Table};
use crate::input::keys::Key;

const TEXT: &str = "backup\ta\tn\tr\tfailed\t10\thttps://boards.example/a\tnote a\nbackup\tb\tn\tr\tok\t20\thttps://boards.example/b\tnote b\nitem\ti1\tns-a\ta\tfailed\t5\n";

fn table() -> Table {
    let (rows, stats) = parse(TEXT);
    let mut t = Table::default();
    t.update(rows, stats, true);
    t
}

#[test]
fn enter_on_a_row_with_items_asks_for_its_page_and_says_nothing() {
    let t = table();
    let mut s = Select::new(true);
    s.input(vec![Key::Enter], &t.view());
    assert_eq!((s.want.as_deref(), s.text.as_deref()), (Some("a"), None));
}

#[test]
fn enter_on_a_row_without_items_says_its_note_and_url() {
    let t = table();
    let mut s = Select::new(true);
    s.input(vec![Key::Down, Key::Enter], &t.view());
    assert_eq!((s.want.as_deref(), s.text.as_deref()), (None, Some("note b · https://boards.example/b")));
}

#[test]
fn the_keys_behind_an_enter_that_opens_are_not_the_lists_but_the_focus_is() {
    let t = table();
    let mut s = Select::new(true);
    s.input(vec![Key::Enter, Key::Down, Key::Enter, Key::Out], &t.view());
    assert_eq!((s.at, s.want.as_deref(), s.has), (0, Some("a"), false), "no move, no second Enter, the focus lost still counts");
}

#[test]
fn a_move_of_the_keyboard_typed_behind_an_enter_that_opens_is_dropped_too() {
    let t = table();
    let mut s = Select::new(true);
    s.input(vec![Key::Enter, Key::Right, Key::ArrowUp], &t.view());
    assert_eq!((s.want.as_deref(), s.toward), (Some("a"), None));
}
