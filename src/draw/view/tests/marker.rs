//! draw/view/marker.rs: a scroll marker's whole line, trailing blanks and escapes kept: `width` columns, the mark one in from the edge, and the old bytes where it is not drawn.
use super::super::marker::line;
use crate::draw::fg;

fn cols(line: &str) -> Vec<char> {
    let mut esc = false;
    line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect()
}

#[test]
fn a_marker_with_no_mark_is_the_dim_text_padded_to_the_width() {
    assert_eq!(line('▼', 3, 26, None), format!("{}{:<26}\x1b[0m", fg("dim"), " ▼ 3 more"));
    assert_eq!(line('▲', 12, 10, None), format!("{}{:<10}\x1b[0m", fg("dim"), " ▲ 12 more"));
}

#[test]
fn the_mark_stands_in_the_column_of_a_headers_plus_and_the_line_keeps_its_width() {
    let marked = line('▼', 3, 26, Some(("●", "wait")));
    assert_eq!(marked, format!("{d}{:<24}{}●{d} \x1b[0m", " ▼ 3 more", fg("wait"), d = fg("dim")));
    let c = cols(&marked);
    assert_eq!((c.len(), c[24], c[25]), (26, '●', ' '), "26 columns, the glyph one in from the edge, a blank at it");
}

#[test]
fn a_marker_whose_text_and_mark_do_not_both_fit_is_the_plain_one() {
    // " ▼ 3 more" is 9 columns: 12 take the mark, 11 do not
    assert_eq!(line('▼', 3, 11, Some(("●", "wait"))), line('▼', 3, 11, None));
    assert_eq!(cols(&line('▼', 3, 12, Some(("●", "wait")))).len(), 12);
    assert_ne!(line('▼', 3, 12, Some(("●", "wait"))), line('▼', 3, 12, None));
}
