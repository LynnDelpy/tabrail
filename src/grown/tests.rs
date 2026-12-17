//! grown.rs: the back mark's row and the rows it takes.
use super::{bar, split, top};
use crate::input::{click, keys::Key, Click};

#[test]
fn the_back_mark_takes_one_row_of_a_grown_panel_that_has_two() {
    assert_eq!((bar(true, 20), bar(true, 2), bar(true, 1), bar(true, 0), bar(false, 20)), (1, 1, 0, 0, 0));
}

#[test]
fn the_back_mark_is_cut_or_padded_to_the_width() {
    let plain = |w| top(w).replace("\x1b[0m", "");
    assert!(plain(40).contains("◂ back") && plain(40).contains("Esc"));
    assert_eq!(top(3).matches('◂').count(), 1);
    assert!(top(0).ends_with("\x1b[0m"));
}

fn press(report: &str, down: bool) -> Click {
    click(report, down).unwrap()
}

#[test]
fn esc_and_a_press_on_the_top_row_take_the_page_back_only_while_it_is_grown() {
    let (mut keys, mut clicks) = (vec![Key::Down, Key::Esc, Key::Up], vec![press("0;5;1", true), press("0;5;3", true)]);
    assert!(split(&mut keys, &mut clicks, true));
    assert!(keys == [Key::Down, Key::Up] && clicks.len() == 1 && clicks[0].row == 3, "Esc and the row-1 press are taken");
    let (mut keys, mut clicks) = (vec![Key::Esc], vec![press("0;5;1", true)]);
    assert!(!split(&mut keys, &mut clicks, false), "nothing is grown: nothing goes back");
    assert!(keys.is_empty() && clicks.len() == 1, "Esc is none of the panel's keys, a press on row 1 is its row's");
}

#[test]
fn only_a_left_press_counts_not_a_release_a_right_press_or_a_drag() {
    let mut clicks = vec![press("0;5;1", false), press("2;5;1", true), press("32;5;1", true)];
    assert!(!split(&mut Vec::new(), &mut clicks, true) && clicks.len() == 3);
    assert!(split(&mut vec![Key::Esc], &mut clicks, true) && clicks.len() == 3, "Esc alone, the others stay");
}
