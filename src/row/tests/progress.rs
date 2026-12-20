//! row.rs with progress (`@progress`, progress.rs): the glyph in front of the status, the percent and the program only where the name keeps 8
//! characters, always 26 wide. A row without progress: row/tests.rs, byte for byte.
use super::{made, pad};
use crate::draw::tree::Lead;
use crate::model::Tab;
use crate::row::tab;

/// The row at `width` and `now` as it shows: escape sequences dropped.
pub(super) fn at(t: &Tab, lead: &Lead, width: usize, now: i64) -> String {
    let (mut out, mut chars) = (String::new(), tab(t, lead, width, now).chars().collect::<Vec<_>>().into_iter());
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            chars.by_ref().find(|&c| c == 'm');
        } else {
            out.push(c);
        }
    }
    out
}

/// A work pane whose tab is named `abcdefghijklmnop`, `make` in it, reporting `raw` at 0.
pub(super) fn busy(raw: &str) -> Tab {
    made(&[(17, "make"), (27, raw)])
}

#[test]
fn the_glyph_and_the_percent_end_the_row_after_the_program() {
    // 3 + 8 of the name keep: glyph " ▄" 2 + percent " 42%" 4 + program " · make" 7 = 24 <= 26, the name cut to 10
    assert_eq!(at(&busy("1;42;0"), &pad(1), 26, 0), "   abcdefghij · make ▄ 42%");
    assert_eq!(at(&busy("2;42;0"), &pad(1), 26, 0), "   abcdefghij · make ✗ 42%");
    assert_eq!(at(&busy("4;42;0"), &pad(1), 26, 0), "   abcdefghij · make ⏸ 42%");
    assert_eq!(at(&busy("3;42;0"), &pad(1), 26, 0), "   abcdefghijklmn · make ◌", "indeterminate has no percent");
}

#[test]
fn narrow_rows_keep_the_glyph_then_the_percent_then_the_program() {
    // two levels down: the program (7) would leave the name 6: it goes, the percent (4) stays, the name is cut to 14
    assert_eq!(at(&busy("1;42;0"), &pad(4), 26, 0), "      abcdefghijklmn ▄ 42%");
    // deeper: 12 + 2 + 8 + 2 + 4 = 28 > 26: only the glyph is left, whatever it takes of the name
    assert_eq!(at(&busy("1;42;0"), &pad(12), 26, 0), "              abcdefghij ▄");
    // wider rows have room for all of it, the name whole, the glyph and the percent at the right edge
    assert_eq!(at(&busy("1;100;0"), &pad(1), 40, 0), "   abcdefghijklmnop · make        █ 100%");
}

#[test]
fn the_glyph_stands_in_front_of_the_status() {
    let claude = made(&[(7, "thinking"), (8, "0"), (17, "claude"), (27, "3;0;100")]);
    assert_eq!(at(&claude, &pad(1), 26, 100), "   abcdefghijklmn ✳ ◌ … 1m");
    let failed = made(&[(13, "1"), (14, "1270"), (17, "vim"), (27, "1;42;0")]);
    assert_eq!(at(&failed, &pad(1), 26, 0), "   abcdefghij ▄ 42% ✗ 1270");
}

#[test]
fn every_row_is_exactly_as_wide_as_the_sidebar() {
    for raw in ["1;0;0", "1;42;0", "1;100;0", "2;7;0", "3;0;0", "4;99;0"] {
        for n in [1, 2, 4, 10, 12] {
            for width in [20, 26, 40] {
                for tab_ in [busy(raw), made(&[(2, "ab"), (7, "writing"), (8, "0"), (17, "claude"), (27, raw)])] {
                    assert_eq!(at(&tab_, &pad(n), width, 5).chars().count(), width, "{raw} pad {n} width {width}");
                }
            }
        }
    }
}

#[test]
fn the_glyph_has_the_colour_of_its_state_and_a_row_without_one_has_none_of_it() {
    let line = |raw| tab(&busy(raw), &pad(1), 26, 0);
    assert!(line("1;42;0").contains("\x1b[38;2;249;226;175m ▄ 42%"), "busy");
    assert!(line("2;42;0").contains("\x1b[38;2;243;139;168m ✗ 42%"), "an error is red");
    assert!(line("4;42;0").contains("\x1b[38;2;108;112;134m ⏸ 42%"), "paused is dim");
    assert!(!line("").contains("▄") && !line("9;9;0").contains("▄"), "none, or a value that is no progress");
}

#[test]
fn a_progress_that_has_ended_leaves_the_row_as_it_was() {
    let plain = |command| made(&[(17, command)]);
    let ended = |command| made(&[(17, command), (27, "1;42;0")]);
    assert_eq!(tab(&ended("zsh"), &pad(1), 26, 4), tab(&plain("zsh"), &pad(1), 26, 4), "a shell in the foreground for 4 s");
    assert_eq!(tab(&ended("make"), &pad(1), 26, 301), tab(&plain("make"), &pad(1), 26, 301), "nothing for 5 minutes");
    assert_ne!(tab(&ended("make"), &pad(1), 26, 4), tab(&plain("make"), &pad(1), 26, 4), "make runs: it shows");
}
