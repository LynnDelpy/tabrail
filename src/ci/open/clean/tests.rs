//! ci/open/clean.rs: a log's escape sequences and control characters never reach the screen.
use super::{lines, strip};

#[test]
fn colour_goes_whole_not_only_its_escape() {
    assert_eq!(strip("\x1b[1;31mred\x1b[0m ok"), "red ok");
    assert_eq!(strip("\x1b[2K\x1b[1Gdone"), "done");
}

#[test]
fn title_hyperlink_and_device_strings_go_whole_ended_by_bel_or_st() {
    assert_eq!(strip("a\x1b]0;evil title\x07b"), "ab");
    assert_eq!(strip("\x1b]8;;http://x.example\x1b\\link\x1b]8;;\x1b\\!"), "link!");
    assert_eq!(strip("\x1bPq data\x1b\\x"), "x");
    assert_eq!(strip("\x1b_app\x1b\\\x1b^pm\x1b\\y"), "y");
}

#[test]
fn a_sequence_not_finished_ends_with_its_line_and_never_eats_the_next() {
    assert_eq!(strip("ok\x1b]0;never ended"), "ok");
    assert_eq!(strip("ok\x1b[3"), "ok");
    assert_eq!(strip("ok\x1b"), "ok");
    assert_eq!(lines("a\x1b]0;x\nb\n", 10), ["a", "b"]);
}

#[test]
fn two_byte_and_charset_escapes_and_the_c1_forms_go() {
    assert_eq!(strip("a\x1b7b\x1b(Bc\x1bMd"), "abcd");
    assert_eq!(strip("a\u{9b}31mb\u{9d}0;t\u{9c}c"), "abc");
    assert_eq!(strip("\x1b\x1b[31mx"), "x");
}

#[test]
fn no_control_character_is_left_and_a_tab_is_a_blank() {
    for c in (0u32..0x20).chain(0x7f..0xa0).filter_map(char::from_u32) {
        let out = strip(&format!("a{c}b"));
        assert!(!out.chars().any(char::is_control), "{c:?} left {out:?}");
    }
    assert_eq!(strip("a\tb\x07"), "a b");
}

#[test]
fn a_carriage_return_keeps_what_follows_its_last_and_the_tail_is_what_counts() {
    assert_eq!(lines("10%\r50%\r100%\nnext\r\n", 10), ["100%", "next"]);
    assert_eq!(lines("1\n2\n3\n4\n", 2), ["3", "4"]);
    assert!(lines("", 5).is_empty());
    assert_eq!(strip(&"x".repeat(5000)).len(), 1000, "a long line is cut");
}
