//! row.rs with what a refused push or merge left (`@gate_wait`, model/wait.rs): `⇡2`, `⇡+` from ten, `⇡` for a merge, in front of the status after the progress and
//! before the count of panes and the program, only where the name keeps 8 characters, never wider than the row was. A tab with none: byte for byte as before.
use super::count::split;
use super::progress::at;
use super::{made, pad};
use crate::model::{Tab, WAIT};
use crate::row::tab;

/// A Claude tab (`✳`) that waits for the user, with `@gate_wait` as `raw` (none where it is empty).
fn chat(raw: &str) -> Tab {
    made(&[(7, "waiting"), (8, "0"), (17, "claude"), (WAIT, raw)])
}

#[test]
fn the_mark_and_the_count_stand_in_front_of_the_status() {
    let row = |raw: &str| at(&chat(raw), &pad(1), 26, 100);
    assert_eq!(row("2;/srv/repo-a"), "   abcdefghij ✳ ⇡2 ● waits");
    assert_eq!(row("1;/srv/repo-a"), "   abcdefghij ✳ ⇡1 ● waits");
    assert_eq!(row("9;/srv/repo-a"), "   abcdefghij ✳ ⇡9 ● waits");
    assert_eq!(row("10;/srv/repo-a"), "   abcdefghij ✳ ⇡+ ● waits");
    assert_eq!(row("12;/srv/repo-a"), "   abcdefghij ✳ ⇡+ ● waits");
    assert_eq!(row("merge;/srv/repo-a"), "   abcdefghijk ✳ ⇡ ● waits", "a merge: the mark without a count");
    assert_eq!(at(&made(&[(17, "claude"), (WAIT, "2;/r")]), &pad(1), 26, 100), "   abcdefghijklmnop ✳   ⇡2", "no status: the mark ends the row, at the edge");
}

#[test]
fn no_count_junk_or_no_option_is_the_row_of_a_tab_that_never_had_one() {
    for p in [1, 3, 5, 6, 7, 9] {
        let plain = tab(&chat(""), &pad(p), 26, 100);
        for raw in ["x", "0;/r", "2", "2;", ";/r", "merge", "-2;/r", "2;/r\x1b[2J"] {
            assert_eq!(tab(&chat(raw), &pad(p), 26, 100), plain, "{raw:?} at pad {p}");
        }
        assert!(!plain.contains('⇡'));
    }
}

#[test]
fn a_shell_tab_has_no_mark_whatever_its_option_says() {
    let shell = made(&[(17, "zsh"), (WAIT, "2;/r")]);
    assert_eq!(tab(&shell, &pad(1), 26, 100), tab(&made(&[(17, "zsh")]), &pad(1), 26, 100));
}

#[test]
fn the_mark_is_in_the_needs_you_colour_in_front_of_the_status_byte_for_byte() {
    assert_eq!(tab(&chat("2;/srv/repo-a"), &pad(1), 26, 100),
               "\x1b[38;2;166;173;200m   abcdefghij\x1b[0m\x1b[38;2;108;112;134m ✳\x1b[38;2;243;139;168m ⇡2\x1b[38;2;243;139;168m ● waits\x1b[0m");
}

#[test]
fn a_narrow_row_drops_the_program_first_then_the_mark_and_never_the_status() {
    let row = |p| at(&chat("2;/r"), &pad(p), 26, 100);
    assert_eq!(row(3), "     abcdefgh ✳ ⇡2 ● waits", "pad 3 is 13 + status 8 + mark 3 + program 2 = 26: all of it, the name down to its 8");
    assert_eq!(row(4), "      abcdefghi ⇡2 ● waits", "the program (2) would leave the name 7: it goes first");
    assert_eq!(row(5), "       abcdefgh ⇡2 ● waits", "pad 5 is 15 + 8 + 3 = 26: the mark still, the name at 8");
    assert_eq!(row(6), "        abcdefgh ✳ ● waits", "16 + 8 + 3 = 27: no room for the mark (3 cells), the program (2) still fits");
    assert_eq!(row(7), at(&chat(""), &pad(7), 26, 100), "and from here the row is what a tab with no mark has");
    assert_eq!(row(7), "         abcdefghi ● waits");
}

#[test]
fn the_mark_comes_after_the_glyph_and_the_percent_of_progress_and_before_the_count_and_the_program() {
    let busy = |raw: &str| made(&[(7, "waiting"), (8, "0"), (17, "claude"), (27, "1;42;0"), (WAIT, raw)]);
    assert_eq!(at(&busy("2;/r"), &pad(1), 26, 0), "   abcdefghi ▄ 42% ● waits", "11 + 8 + glyph and percent 6 = 25: the mark (3) has no room, the percent stays");
    assert_eq!(at(&busy("2;/r"), &pad(1), 40, 0), "   abcdefghijklmnop ✳   ▄ 42% ⇡2 ● waits");
    assert_eq!(at(&busy("2;/r"), &pad(3), 26, 0), "     abcdefgh ▄ ⇡2 ● waits", "pad 3: the percent (4) does not fit, the glyph does, and then the mark");
    assert_eq!(at(&busy(""), &pad(3), 26, 0), "     abcdefghi ✳ ▄ ● waits", "the program (2) fits where the mark (3) did not: it was the mark that took its room");
    assert_eq!(at(&chat("2;/r"), &pad(1), 40, 100), "   abcdefghijklmnop ✳         ⇡2 ● waits", "a wide row: the mark stands in front of the status at the edge");
}

#[test]
fn the_mark_never_makes_a_narrow_row_wider_than_it_was() {
    for (w, p) in [(26, 1), (26, 5), (20, 1), (14, 1), (12, 3), (9, 0), (3, 0), (0, 0)] {
        let (with, without) = (at(&chat("12;/r"), &pad(p), w, 100), at(&chat(""), &pad(p), w, 100));
        assert!(with.chars().count() <= without.chars().count().max(w), "width {w} pad {p}: {with:?}");
    }
}

#[test]
fn a_split_tab_keeps_the_count_of_panes_after_the_mark_only_where_the_name_keeps_8() {
    let two = |raw: &str| split(2, &[(7, "waiting"), (8, "0"), (17, "claude"), (WAIT, raw)], "zsh");
    assert_eq!(at(&two("2;/r"), &pad(1), 40, 100), "   abcdefghijklmnop ▥2 ✳      ⇡2 ● waits", "after the name: the count, the program; at the edge: the mark, the status");
    // pad 4: 14 + status 8 + mark 3 = 25 holds the mark; the count (3 more) would leave the name 6 of its 8: it goes, and so does the program
    assert_eq!(at(&two("2;/r"), &pad(4), 26, 100), "      abcdefghi ⇡2 ● waits");
    assert_eq!(at(&two(""), &pad(4), 26, 100), "      abcdefghi ▥2 ● waits", "with no mark the count fits (14 + 8 + 3 = 25), the name keeps 9");
    for p in 0..12 {
        let (with, without) = (at(&two("12;/r"), &pad(p), 26, 100), at(&two(""), &pad(p), 26, 100));
        assert!(with.chars().count() <= without.chars().count().max(26), "pad {p}: {with:?}");
    }
}
