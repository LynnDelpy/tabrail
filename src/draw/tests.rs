//! draw.rs: what `changes` writes, the part no tmux is needed for. The cursor ends at home after
//! every write: a pane that loses rows then takes the ones below the cursor away instead of moving
//! them into the history the sidebar's pane keeps empty (spec-memory CAP-1, src/main.rs).
use super::{changes, rgb};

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

#[test]
fn a_palette_setting_is_read_pair_by_pair_and_a_bad_colour_dropped() {
    let set = super::parse("text=#E8E2DD, current=bfa2d6,busy=nope,dim=12345,done");
    assert_eq!(set, vec![("text".to_string(), "e8e2dd".to_string()), ("current".to_string(), "bfa2d6".to_string())]);
    assert!(super::parse("").is_empty());
}

#[test]
fn without_a_palette_setting_the_colours_are_mocha() {
    assert_eq!((super::hex("current"), super::hex("fail"), super::hex("anything")), ("b4befe".into(), "f38ba8".into(), super::DIM.to_string()));
    assert_eq!((super::hex("failed"), super::hex("wait")), ("fab387".into(), "f38ba8".into()), "the failed mark has a colour of its own, `fail` is still `wait`'s");
}

#[test]
fn the_failed_mark_takes_a_palette_pair_of_its_own_and_fail_is_wait() {
    let set = super::parse("failed=112233, wait=445566");
    let got = |k| super::pick(&set, k);
    assert_eq!((got("failed"), got("wait"), got("fail"), got("busy")), ("112233".into(), "445566".into(), "445566".into(), "f9e2af".into()));
}

#[test]
fn an_ansi_value_is_the_terminals_own_palette_entry_and_a_hex_one_is_as_it_was() {
    assert_eq!([rgb(38, "ansi:7"), rgb(48, "ansi:0"), rgb(38, "ansi:15"), rgb(38, "cdd6f4"), rgb(48, "1e1e2e")],
               ["\x1b[38;5;7m", "\x1b[48;5;0m", "\x1b[38;5;15m", "\x1b[38;2;205;214;244m", "\x1b[48;2;30;30;46m"]);
}

mod chats;
mod attention;
