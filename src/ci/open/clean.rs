//! The open run's text (open.rs): what a command printed, a line at a time, with every escape sequence and control character
//! out of it. A log holds colour, window titles (OSC), hyperlinks and worse: whole sequences go, never only their ESC, and
//! nothing a command prints steers or paints the panel's terminal.
use std::iter::Peekable;
use std::str::Chars;

const LONG: usize = 1000; // characters of a line kept

fn between(c: char, a: char, b: char) -> bool {
    (a..=b).contains(&c)
}

/// CSI, after its introducer: parameters and intermediates, then a last byte.
fn csi(it: &mut Peekable<Chars>) {
    while it.next_if(|&c| between(c, ' ', '?')).is_some() {}
    it.next_if(|&c| between(c, '@', '~'));
}

/// OSC, DCS and the other strings, after their introducer: up to BEL or ST (ESC `\`), or the line's end.
fn string(it: &mut Peekable<Chars>) {
    while let Some(c) = it.next() {
        match c {
            '\x07' | '\u{9c}' => break,
            '\x1b' => {
                it.next_if_eq(&'\\');
                break;
            }
            _ => {}
        }
    }
}

/// `line` without escape sequences and control characters (a tab is a blank); a sequence not finished ends with the line.
pub fn strip(line: &str) -> String {
    let (mut out, mut it) = (String::new(), line.chars().peekable());
    while let Some(c) = it.next() {
        match c {
            '\x1b' => match it.peek().copied() {
                Some('\x1b') | None => {} // another starts, or the line ends
                Some('[') => {
                    it.next();
                    csi(&mut it);
                }
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    it.next();
                    string(&mut it);
                }
                Some(c) if between(c, ' ', '/') => { // ESC ( B: intermediates, then a last byte
                    while it.next_if(|&c| between(c, ' ', '/')).is_some() {}
                    it.next_if(|&c| between(c, '0', '~'));
                }
                Some(_) => {
                    it.next(); // a two-byte escape
                }
            },
            '\u{9b}' => csi(&mut it),
            '\u{90}' | '\u{98}' | '\u{9d}' | '\u{9e}' | '\u{9f}' => string(&mut it),
            '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.chars().take(LONG).collect()
}

/// The last `keep` lines of `text`, each stripped; a carriage return keeps what follows its last one (a progress bar draws
/// over itself).
pub fn lines(text: &str, keep: usize) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().rev().take(keep).map(|l| strip(l.trim_end_matches('\r').rsplit('\r').next().unwrap_or(""))).collect();
    lines.reverse();
    lines
}

#[cfg(test)]
mod tests;
