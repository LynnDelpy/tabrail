//! look/class.rs: the marks.
use crate::{draw::fg, look::class::{mark, Class::*}};

#[test]
fn the_marks_differ_in_glyph_under_shapes_and_in_colour_under_dots() {
    let all = [NeedsYou, Working, Done, Idle, Failed];
    let shapes: Vec<&str> = all.iter().map(|c| mark(*c, true).0).collect();
    let dots: Vec<&str> = all.iter().map(|c| mark(*c, false).0).collect();
    let colours: Vec<String> = all.iter().map(|c| fg(mark(*c, false).1)).collect();
    let distinct = |v: &[String]| v.iter().enumerate().all(|(i, a)| v.iter().skip(i + 1).all(|b| a != b));
    assert_eq!((shapes, dots), (vec!["◆", "▶", "✓", "○", "✗"], vec!["●"; 5]));
    assert!(distinct(&colours), "five classes, five colours: {colours:?}");
    assert!(distinct(&all.iter().map(|c| mark(*c, true).0.to_string()).collect::<Vec<_>>()), "no colour alone tells the shapes apart");
    assert_eq!(all.map(|c| mark(c, true).1), all.map(|c| mark(c, false).1), "a glyph keeps its colour");
    assert_eq!(colours.iter().map(String::as_str).collect::<Vec<_>>(),
               ["\x1b[38;2;243;139;168m", "\x1b[38;2;249;226;175m", "\x1b[38;2;166;227;161m", "\x1b[38;2;108;112;134m", "\x1b[38;2;250;179;135m"],
               "Mocha: the row's own colours for waiting, busy, done and dim, peach for failed");
}
