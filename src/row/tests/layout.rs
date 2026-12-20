//! row.rs with progress at the edges of the layout: where the percent and the glyph go, and a narrow row that never gets wider.
use super::progress::{at, busy};
use super::{made, pad};
use crate::draw::tree::Lead;

#[test]
fn the_percent_and_the_glyph_go_exactly_where_the_name_keeps_8() {
    // 10 + 2 + 8 of the name, the glyph 2, the percent 4 = 26: still there; one level deeper it would leave the name 7: the glyph only
    assert_eq!(at(&busy("1;42;0"), &pad(10), 26, 0), "            abcdefgh ▄ 42%");
    assert_eq!(at(&busy("1;42;0"), &pad(11), 26, 0), "             abcdefghijk ▄");
    // a Claude tab writing for a minute (` ✎ 1m`, 5): 5 + 2 + 8 + 5 + 2 + 4 = 26 fit with the percent and no program, one more level and the
    // percent goes (27), which leaves room for the program
    let claude = made(&[(7, "writing"), (8, "0"), (17, "claude"), (27, "1;42;60")]);
    assert_eq!(at(&claude, &pad(5), 26, 60), "       abcdefgh ▄ 42% ✎ 1m");
    assert_eq!(at(&claude, &pad(6), 26, 60), "        abcdefghi ✳ ▄ ✎ 1m");
}

#[test]
fn the_glyph_never_makes_a_narrow_row_wider_than_it_was() {
    for cols in [0, 1, 2, 5] {
        for pad_ in [0, 1, 4] {
            for width in 8..=26 {
                let lead = Lead { text: "x".repeat(cols), cols, pad: pad_ };
                for raw in ["1;42;0", "3;0;0"] {
                    let with = at(&made(&[(7, "thinking"), (8, "0"), (17, "claude"), (27, raw)]), &lead, width, 5).chars().count();
                    let without = at(&made(&[(7, "thinking"), (8, "0"), (17, "claude")]), &lead, width, 5).chars().count();
                    assert!(with <= without, "cols {cols} pad {pad_} width {width} {raw}: {with} > {without}");
                }
            }
        }
    }
}
