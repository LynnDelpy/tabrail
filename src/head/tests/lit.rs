//! head::lit_in: every further colour of a lit header becomes `dark`, whether the row has hex colours or the terminal theme's palette entries.
use crate::head::lit_in;

fn lit(row_colours: [&str; 3], text: &str, dark: &str) -> (String, String) {
    let (tint, [a, b, c]) = ("#010203", row_colours);
    let line = format!("guide\x1b[48;2;1;2;3m{text}\x1b[1mname{a} 2m{text} 3{b} end{c}\x1b[0m");
    let want = format!("guide{}{dark}\x1b[1mname{dark} 2m{dark} 3{dark} end{dark}\x1b[0m", crate::draw::tree::colour(tint, 48));
    (lit_in(&line, tint, text, dark), want)
}

#[test]
fn a_lit_header_turns_every_colour_of_its_text_into_dark_in_hex_and_in_the_terminal_themes_indices() {
    let (got, want) = lit(["\x1b[38;2;10;20;30m", "\x1b[38;2;1;2;3m", "\x1b[38;2;4;5;6m"], "\x1b[38;2;205;214;244m", "\x1b[38;2;30;30;46m");
    assert_eq!(got, want, "hex, as it always did");
    let (got, want) = lit(["\x1b[38;5;3m", "\x1b[38;5;8m", "\x1b[38;5;1m"], "\x1b[38;5;15m", "\x1b[38;5;0m");
    assert_eq!(got, want, "the terminal theme: black on the band, which is lit to a brightest channel of 200");
    let (got, want) = lit(["\x1b[38;5;3m", "\x1b[38;2;1;2;3m", "\x1b[38;5;1m"], "\x1b[38;5;15m", "\x1b[38;5;0m");
    assert_eq!(got, want, "a row of both kinds");
    assert_eq!(lit_in("no band here\x1b[38;5;3m", "#010203", "\x1b[38;5;15m", "\x1b[38;5;0m"), "no band here\x1b[38;5;3m", "a line the header's band is not in stays as it is");
}
