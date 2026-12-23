//! row.rs with the count of a split tab's panes (`▥2`, from two; `▥+` from ten): after the name, before the program, only where the name
//! keeps 8 characters, after the glyph and the percent of progress in priority and before the program; never wider than the row was.
use super::progress::at;
use super::{made, pad};
use crate::draw::tree::Lead;
use crate::model::{tabs, Tab, FIELDS};

/// A window of `n` panes, the active one with `facts` (field index, value) as `made` has it, the others running `others`.
pub(super) fn split(n: usize, facts: &[(usize, &str)], others: &str) -> Tab {
    let one = made(facts);
    let lines: Vec<String> = (0..n).map(|i| {
        let mut f: Vec<String> = (0..FIELDS.len()).map(|k| one.field(k).to_string()).collect();
        if i > 0 {
            (f[6], f[15], f[17], f[27]) = ("0".into(), format!("%{}", i + 1), others.into(), String::new());
        }
        f.join("\t")
    }).collect();
    tabs(&lines).remove(0)
}

#[test]
fn a_tab_of_two_or_more_panes_shows_the_count_after_the_name_and_before_the_program() {
    let row = |n, facts: &[(usize, &str)]| at(&split(n, facts, "zsh"), &pad(1), 26, 100).trim_end().to_string();
    assert_eq!(row(2, &[(17, "zsh")]), "   abcdefghijklmnop ▥2");
    assert_eq!(row(9, &[(17, "zsh")]), "   abcdefghijklmnop ▥9");
    assert_eq!(row(10, &[(17, "zsh")]), "   abcdefghijklmnop ▥+");
    assert_eq!(row(40, &[(17, "zsh")]), "   abcdefghijklmnop ▥+");
    assert_eq!(row(2, &[(17, "vim")]), "   abcdefghijklmn ▥2 · vim");
    assert_eq!(row(3, &[(7, "writing"), (8, "40"), (17, "claude")]), "   abcdefghijklm ▥3 ✳ ✎ 1m");
    assert_eq!(row(1, &[(17, "zsh")]), "   abcdefghijklmnop");
}

#[test]
fn the_count_comes_after_the_percent_and_before_the_program_where_the_name_keeps_8() {
    let claude = split(2, &[(7, "writing"), (8, "40"), (17, "claude")], "zsh");
    // pad 1: 3 + 8 + status 5 + count 3 = 19, the program ` ✳` 2 more = 21: both, the name cut to 13
    assert_eq!(at(&claude, &pad(1), 26, 100).trim_end(), "   abcdefghijklm ▥2 ✳ ✎ 1m");
    // pad 7: 9 + 8 + 5 + 3 = 25 holds the count; the program (+2) would leave the name 7: it goes first
    assert_eq!(at(&claude, &pad(7), 26, 100), "         abcdefghi ▥2 ✎ 1m");
    // pad 8 is 26: the count still, the name down to its 8; pad 9 is 27: no room for the count (3 cells), the program (2) still fits at 26,
    // and the row is what a tab of one pane has
    assert_eq!(at(&claude, &pad(8), 26, 100), "          abcdefgh ▥2 ✎ 1m");
    assert_eq!(at(&claude, &pad(9), 26, 100), "           abcdefgh ✳ ✎ 1m");
    assert_eq!(at(&claude, &pad(9), 26, 100), at(&made(&[(7, "writing"), (8, "40"), (17, "claude")]), &pad(9), 26, 100));
    // glyph and percent first (2 + 4), then the count (3), then the program: pad 1 is 11 + 6 + 3 = 20, `· vim` 6 more is 26
    assert_eq!(at(&split(2, &[(17, "vim"), (27, "1;42;0")], "zsh"), &pad(1), 26, 0), "   abcdefgh ▥2 · vim ▄ 42%");
    let busy = split(2, &[(17, "make"), (27, "1;42;0")], "zsh");   // `· make` is 7: the program goes, the count stays
    assert_eq!(at(&busy, &pad(1), 26, 0), "   abcdefghijklmn ▥2 ▄ 42%");
    assert_eq!(at(&busy, &pad(7), 26, 0), "         abcdefgh ▥2 ▄ 42%");
    assert_eq!(at(&busy, &pad(8), 26, 0), "          abcdefghij ▄ 42%");
}

#[test]
fn a_split_tab_row_is_dim_after_the_name_byte_for_byte() {
    assert_eq!(crate::row::tab(&split(2, &[(17, "zsh")], "zsh"), &pad(1), 26, 100),
               "\x1b[38;2;166;173;200m   abcdefghijklmnop\x1b[0m\x1b[38;2;108;112;134m ▥2    \x1b[38;2;108;112;134m\x1b[0m");
}

#[test]
fn the_count_never_makes_a_narrow_row_wider_than_it_was() {
    for cols in 0..=5 {
        for pad_ in 0..=4 {
            for width in 8..=26 {
                let lead = Lead { text: "x".repeat(cols), cols, pad: pad_ };
                for (n, raw) in [(2, ""), (10, "1;42;0"), (3, "2;0;0"), (2, "3;0;0")] {
                    let facts = [(7, "thinking"), (8, "0"), (17, "claude"), (27, raw)];
                    let (with, without) = (at(&split(n, &facts, "zsh"), &lead, width, 5), at(&made(&facts), &lead, width, 5));
                    assert_eq!(with.chars().count(), without.chars().count(), "{n} panes, cols {cols} pad {pad_} width {width}: as wide as it was");
                    for g in ['▁', '▄', '✗', '◌'] {   // the count never takes the glyph's room, nor the percent's: they come first
                        assert_eq!(with.contains(g), without.contains(g), "{n} panes, {raw}, cols {cols} pad {pad_} width {width}: {with:?} {without:?}");
                    }
                    assert_eq!(with.contains('%'), without.contains('%'), "{n} panes, {raw}, cols {cols} pad {pad_} width {width}: the percent");
                }
            }
        }
    }
}
