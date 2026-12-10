//! draw.rs: what `changes` writes, the part no tmux is needed for. The cursor ends at home after
//! every write: a pane that loses rows then takes the ones below the cursor away instead of moving
//! them into the history the sidebar's pane keeps empty (spec-memory CAP-1, src/main.rs).
use super::changes;

#[test]
fn nothing_changed_writes_nothing() {
    let mut shown = vec!["a".to_string(), "b".to_string()];
    assert_eq!(changes(&mut shown, vec!["a".to_string(), "b".to_string()]), "");
}

#[test]
fn a_changed_row_is_placed_and_the_cursor_goes_home() {
    let mut shown = vec!["a".to_string(), "b".to_string()];
    let text = changes(&mut shown, vec!["a".to_string(), "c".to_string()]);
    assert_eq!(text, "\x1b[2;1Hc\x1b[K\x1b[H");   // row 2 only, then home
    assert_eq!(shown, vec!["a".to_string(), "c".to_string()]);
}

#[test]
fn a_new_row_count_clears_the_screen_and_writes_every_row() {
    let mut shown = vec!["a".to_string()];
    let text = changes(&mut shown, vec!["a".to_string(), "b".to_string()]);
    assert_eq!(text, "\x1b[2J\x1b[1;1Ha\x1b[K\x1b[2;1Hb\x1b[K\x1b[H");
}

#[test]
fn home_comes_last_whenever_anything_is_written() {
    let mut shown = Vec::new();
    for lines in [vec!["a".to_string()], vec!["a".to_string(), "b".to_string()], vec!["c".to_string()]] {
        let text = changes(&mut shown, lines);
        assert!(text.ends_with("\x1b[H"), "wrote {text:?} without homing the cursor");
    }
}
