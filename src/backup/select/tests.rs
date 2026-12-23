//! backup/select.rs: the selection, what Enter says (the note, then the URL), the presses, the rows in view.
use super::Select;
use crate::backup::{parse::parse, rows::Row};
use crate::input::{go::Dir, keys::Key, Click};

fn rows(ids: &[&str]) -> Vec<Row> {
    parse(&ids.iter().map(|i| format!("backup\t{i}\tn\tr\tok\t1\thttps://boards.example/{i}\tnote {i}\n")).collect::<String>()).0
}

fn refs(r: &[Row]) -> Vec<&Row> {
    r.iter().collect()
}

fn press(row: usize) -> Click {
    Click { right: false, release: false, motion: false, col: 3, row, with_in: false }
}

#[test]
fn j_and_k_move_and_stop_at_the_ends() {
    let r = rows(&["a", "b", "c"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down; 4], &refs(&r));
    assert_eq!(s.at, 2);
    s.input(vec![Key::Up; 5], &refs(&r));
    assert_eq!(s.at, 0);
}

#[test]
fn enter_says_the_note_then_the_url_and_a_move_takes_it_off() {
    let r = rows(&["a", "b"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down, Key::Enter], &refs(&r));
    assert_eq!(s.text.as_deref(), Some("note b · https://boards.example/b"));
    s.input(vec![Key::Up], &refs(&r));
    assert_eq!(s.text, None);
}

#[test]
fn a_note_alone_a_url_alone_and_neither() {
    let one = |line: &str| parse(line).0;
    for (line, want) in [("backup\tx\td\tr\tok\t1\t\tonly a note\n", "only a note"), ("backup\tx\td\tr\tok\t1\thttps://boards.example/x\n", "https://boards.example/x"),
                         ("backup\tx\td\tr\tok\t1\n", "no note, no URL")] {
        let r = one(line);
        let mut s = Select::new(true);
        s.input(vec![Key::Enter], &refs(&r));
        assert_eq!(s.text.as_deref(), Some(want), "{line:?}");
    }
    let mut s = Select::new(true);
    s.input(vec![Key::Enter, Key::Down], &[]);
    assert_eq!(s.text, None, "no rows: Enter does nothing");
}

#[test]
fn a_left_press_on_a_row_selects_it_and_the_title_the_other_buttons_and_the_bar_are_no_rows() {
    let r = rows(&["a", "b", "c"]);
    let mut s = Select::new(false);
    s.follow(&refs(&r), 5);
    s.press(&[press(4)], &refs(&r), 0);
    assert_eq!(s.at, 2, "line 1 is the title, so the third row is on line 4");
    s.press(&[press(1)], &refs(&r), 0);
    assert_eq!(s.at, 2, "the title is no row");
    s.press(&[Click { right: true, ..press(2) }, Click { release: true, ..press(2) }, Click { motion: true, ..press(2) }], &refs(&r), 0);
    assert_eq!(s.at, 2, "a right press, a release and a move select nothing");
    s.press(&[press(3)], &refs(&r), 1);
    assert_eq!(s.at, 0, "under the back mark the first row is on line 3");
}

#[test]
fn the_selection_stays_on_its_row_when_rows_reorder_and_the_text_goes_with_a_gone_row() {
    let r = rows(&["a", "b", "c"]);
    let mut s = Select::new(true);
    s.follow(&refs(&r), 5);
    s.input(vec![Key::Down, Key::Enter], &refs(&r));
    let moved = rows(&["c", "b", "a"]);
    s.follow(&refs(&moved), 5);
    assert_eq!((s.at, s.text.is_some()), (1, true), "b is still the second");
    let moved = rows(&["c", "a", "b"]);
    s.follow(&refs(&moved), 5);
    assert_eq!(s.at, 2, "b moved, the selection with it");
    s.follow(&refs(&rows(&["x", "y"])), 5);
    assert_eq!(s.text, None, "its row is gone");
}

#[test]
fn an_arrow_toward_another_panel_is_asked_for_once_and_what_is_typed_behind_it_is_dropped() {
    let r = rows(&["a", "b"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Left, Key::Right, Key::Down, Key::Enter], &refs(&r));
    assert_eq!((s.toward, s.at, s.text.is_none()), (Some(Dir::Left), 0, true));
}

mod scrolled;
