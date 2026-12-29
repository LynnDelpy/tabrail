//! Auto switch: whether the terminal's background is light or dark, asked once when a process starts and never per redraw. tmux's `#{client_theme}` first (3.8: `light` or
//! `dark`, empty where the client's terminal reports nothing), else `COLORFGBG` (`FG;BG`, set by some terminals), else dark. No query to the terminal: an answer would come in on
//! the pane's own input.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bg {
    Light,
    Dark,
}

/// What tmux's `#{client_theme}` said.
pub fn tmux(answer: &str) -> Option<Bg> {
    match answer.trim() {
        "light" => Some(Bg::Light),
        "dark" => Some(Bg::Dark),
        _ => None,
    }
}

/// `COLORFGBG`'s background, its last field, as the terminals that set it number the ANSI colours: 0 to 6 and 8 are dark, 7 and 9 to 15 light; `default` or junk is none.
pub fn colorfgbg(value: &str) -> Option<Bg> {
    match value.rsplit(';').next()?.trim().parse::<u8>().ok()? {
        0..=6 | 8 => Some(Bg::Dark),
        7 | 9..=15 => Some(Bg::Light),
        _ => None,
    }
}

/// The background: tmux's answer, else `COLORFGBG`, else dark.
pub fn pick(tmux_answer: &str, fgbg: &str) -> Bg {
    tmux(tmux_answer).or_else(|| colorfgbg(fgbg)).unwrap_or(Bg::Dark)
}
