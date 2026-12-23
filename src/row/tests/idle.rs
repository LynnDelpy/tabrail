//! row.rs in a split tab whose Claude idles in a pane that is not active: the row gives way to the active pane's own status.
use super::count::split;
use super::{pad, progress::at};

#[test]
fn an_idle_claude_in_the_other_pane_gives_the_row_to_the_active_shells_timer() {
    let row = |facts: &[(usize, &str)]| at(&split(2, facts, "claude"), &pad(1), 26, 1000).trim_end().to_string();
    let shell = [(7, "idle"), (8, "700"), (17, "make")];
    assert_eq!(row(&shell), "   abcdefghijk ▥2 · make ◇");
    assert_eq!(row(&[&shell[..], &[(11, "1"), (12, "100")]].concat()), "   abcdefghijklmn ▥2 ⏱ 15m");
    assert_eq!(row(&[(7, "waiting"), (17, "make"), (11, "1"), (12, "100")]), "   abcdefghijkl ▥2 ● waits");
}
