//! backup/select.rs: a press in a list scrolled past its first row selects the row drawn there.
use super::*;

#[test]
fn a_press_in_a_list_scrolled_past_its_first_row_selects_the_row_drawn_there() {
    let r = rows(&["a", "b", "c", "d", "e", "f", "g", "h", "i"]);
    let mut s = Select::new(true);
    s.input(vec![Key::Down; 8], &refs(&r));
    s.follow(&refs(&r), 4);
    assert_eq!(s.top, 5, "the last four rows are in view");
    s.press(&[press(2)], &refs(&r), 0);
    assert_eq!(s.at, 5, "the first row in view is on line 2");
    s.press(&[press(5)], &refs(&r), 0);
    assert_eq!(s.at, 8, "and the last on line 5");
    s.press(&[press(3)], &refs(&r), 1);
    assert_eq!(s.at, 5, "under a back mark the first row in view is on line 3");
}
