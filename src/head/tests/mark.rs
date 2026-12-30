//! head.rs `marked`, look story 7: the needs-you mark of a folded header at the right end, between the count and the ▷ and the +.
use super::{group, TOP};
use crate::draw::tree::Lead;
use crate::head::{lit, marked, START};

const MARK: Option<(&str, &str)> = Some(("●", "wait"));

/// The row as it shows (escape sequences dropped, the start button as ▷).
fn plain(line: &str) -> String {
    let mut esc = false;
    let out: String = line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect();
    out.replace(START, "▷")
}

fn text(name: &str, n: usize, time: Option<&str>, width: usize, mark: Option<(&str, &str)>) -> String {
    plain(&marked(&group(name), &TOP, true, n, time.map(|t| (t.to_string(), "busy")), width, mark).0)
}

#[test]
fn the_mark_is_a_space_and_the_glyph_taken_from_the_padding_after_the_count() {
    assert_eq!(text("Infra", 3, None, 26, MARK), "▸ Infra  3 tabs     ● ▷ + ");
    assert_eq!(text("Infra", 3, None, 26, None), "▸ Infra  3 tabs       ▷ + ");
    assert_eq!(text("Ops", 1, Some("▶ 5s"), 26, MARK), "▸ Ops ▶ 5s  1 tab     ● + ", "after the time and the count, before the +");
    assert_eq!(text("Default", 2, None, 26, MARK), "▸ Default  2 tabs   ● ▷   ", "Default has no +");
}

#[test]
fn the_mark_has_the_colour_it_is_given_and_the_rest_of_the_row_goes_on_dim() {
    let line = marked(&group("Infra"), &TOP, true, 3, None, 26, MARK).0;
    assert!(line.contains(&format!("{} ●\x1b[38;2;108;112;134m {START} + \x1b[0m", crate::draw::fg("wait"))), "{line:?}");
    assert_eq!(line.matches("\x1b[0m").count(), 1);
}

#[test]
fn the_click_columns_are_the_unmarked_rows_where_the_name_is_not_cut() {
    for (name, time) in [("Infra", None), ("Infra", Some("▶ 12m")), ("Default", None), ("Q'a", None)] {
        let at = |m| { let r = marked(&group(name), &TOP, true, 3, time.map(|t| (t.to_string(), "busy")), 26, m); (r.1, r.2) };
        assert_eq!(at(MARK), at(None), "{name} {time:?}");
    }
}

#[test]
fn the_name_gives_way_to_the_mark_and_the_count_goes_before_it() {
    // 26 - 13 for "▸ Abcdefghijk" - 5 for " ▷ + " leaves the whole of "  3 tabs": the mark's 2 columns do not
    assert_eq!(text("Abcdefghijk", 3, None, 26, None), "▸ Abcdefghijk  3 tabs ▷ + ");
    assert_eq!(text("Abcdefghijk", 3, None, 26, MARK), "▸ Abcdefghijk       ● ▷ + ");
    assert_eq!(text("Abcdefghijklmnopqrstuvwxyz", 3, None, 26, MARK), "▸ Abcdefghijklmnopq ● ▷ + ", "the name cut to make room");
}

#[test]
fn the_mark_is_drawn_only_where_the_name_keeps_its_8_characters_or_all_of_a_shorter_one() {
    assert_eq!(text("Abcdefghijklm", 3, None, 17, MARK), "▸ Abcdefgh ● ▷ + ", "8 of 13 characters");
    assert_eq!(text("Abcdefghijklm", 3, None, 16, MARK), "▸ Abcdefghi ▷ + ", "7 would show: the row as it was");
    assert_eq!(text("Abcdefghijklm", 3, None, 16, MARK), text("Abcdefghijklm", 3, None, 16, None));
    assert_eq!(text("Ab", 3, None, 11, MARK), "▸ Ab ● ▷ + ", "a shorter name is kept whole");
    assert_eq!(text("Ab", 3, None, 10, MARK), text("Ab", 3, None, 10, None));
}

#[test]
fn a_lit_header_has_the_mark_dark_like_the_rest_of_its_text() {
    let line = marked(&group("Infra"), &TOP, true, 3, None, 26, MARK).0;
    let lit_line = lit(&line, "#283147");
    assert!(plain(&lit_line).contains('●') && !lit_line.contains(&crate::draw::fg("wait")), "{lit_line:?}");
    assert_eq!(plain(&lit_line), plain(&line), "the same text");
}

#[test]
fn the_threshold_counts_the_lead_and_the_timers_columns() {
    let nested = Lead { text: String::new(), cols: 2, pad: 1 };
    let drawn = |time: Option<&str>, width, mark| plain(&marked(&group("Abcdefghijklm"), &nested, true, 3, time.map(|t| (t.to_string(), "busy")), width, mark).0);
    // the lead's 3 columns, the ▷ and the + (5), the mark's 2 and 10 of the name: 20; with "▶ 5s", the space before it and an end of " + " (7): 23
    assert_eq!((drawn(None, 20, MARK) != drawn(None, 20, None), drawn(None, 19, MARK) == drawn(None, 19, None)), (true, true));
    assert_eq!((drawn(Some("▶ 5s"), 23, MARK) != drawn(Some("▶ 5s"), 23, None), drawn(Some("▶ 5s"), 22, MARK) == drawn(Some("▶ 5s"), 22, None)), (true, true));
}

#[test]
fn the_columns_follow_a_cut_name_to_where_the_text_draws_them() {
    let at = |line: &str, c: char| line.chars().position(|x| x == c).map(|i| i + 1);
    let r = marked(&group("Abcdefghijklmnopqrstuvwxyz"), &TOP, true, 3, None, 26, MARK);
    let line = plain(&r.0);
    assert_eq!((r.1, r.2), (at(&line, '▷').map(|c| (c, c)), at(&line, '+')), "{line:?}: the ▷ and the + where they stand, the name cut for the mark");
    let r = marked(&group("Abcdefghijklmnopqrstuvwxyz"), &TOP, true, 3, Some(("▶ 5s".into(), "busy")), 26, MARK);
    let line = plain(&r.0);
    assert_eq!((r.1, r.2), (at(&line, '▶').map(|c| (c, c + 3)), at(&line, '+')), "{line:?}: the time and the +");
}
