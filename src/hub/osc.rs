//! The OSC 9;4 scanner of the hub's reader (out.rs): what a program reports of its progress, `ESC ] 9 ; 4 ; STATE [; PERCENT]` ended
//! by BEL or `ESC \`, read out of the data of one pane's `%output` lines, which tmux escapes (a byte under 32 and the backslash as
//! `\ooo`, the rest as they are). The scanner keeps its place between lines, so a sequence cut over two of them is read whole; another
//! OSC, a malformed one and one over 64 bytes are skipped, and the scan goes on after them.

const MAX: usize = 64;

/// One report: the state as in OSC 9;4 (0 clear, 1 normal, 2 error, 3 indeterminate, 4 paused), the percent when it came with one (at most 100).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Report {
    pub state: u8,
    pub percent: Option<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum At {
    #[default]
    Text,
    Esc,    // after ESC
    Osc,    // inside ESC ] …
    OscEsc, // inside it, after an ESC: `\` ends it
}

#[derive(Default)]
pub struct Scan {
    at: At,
    buf: Vec<u8>, // the string so far, at most MAX bytes
    over: bool,   // it ran past MAX: ignored when it ends
}

impl Scan {
    /// The data of one `%output` line (tmux's escapes in it still); `found` gets each report in it.
    pub fn feed(&mut self, data: &[u8], mut found: impl FnMut(Report)) {
        let mut i = 0;
        while i < data.len() {
            if self.at == At::Text {
                // an ESC is always escaped (`\033`): nothing but a backslash can start a sequence
                match data[i..].iter().position(|&b| b == b'\\') {
                    Some(k) => i += k,
                    None => return,
                }
            }
            let (b, n) = unescape(&data[i..]);
            i += n;
            self.step(b, &mut found);
        }
    }

    fn step(&mut self, b: u8, found: &mut impl FnMut(Report)) {
        self.at = match (self.at, b) {
            (At::Text | At::Esc | At::OscEsc, 0x1b) => At::Esc,
            (At::Esc | At::OscEsc, b']') => {
                self.buf.clear();
                self.over = false;
                At::Osc
            }
            (At::Osc, 0x07) | (At::OscEsc, b'\\') => {
                parse(&self.buf).filter(|_| !self.over).into_iter().for_each(found);
                At::Text
            }
            (At::Osc, 0x1b) => At::OscEsc,
            (At::Osc, 0x18 | 0x1a) => At::Text, // CAN and SUB end a string without using it
            (At::Osc, _) => {
                if self.buf.len() < MAX { self.buf.push(b) } else { self.over = true }
                At::Osc
            }
            _ => At::Text,
        };
    }
}

/// The byte at the start of `s` and how many it took: `\ooo` (three octal digits) is one, anything else is itself.
fn unescape(s: &[u8]) -> (u8, usize) {
    if let [b'\\', a @ b'0'..=b'7', b @ b'0'..=b'7', c @ b'0'..=b'7', ..] = s {
        return ((a - b'0') << 6 | (b - b'0') << 3 | (c - b'0'), 4);
    }
    (s[0], 1)
}

/// `9;4;STATE` or `9;4;STATE;PERCENT`; anything else is none.
fn parse(payload: &[u8]) -> Option<Report> {
    let [d @ b'0'..=b'4', tail @ ..] = payload.strip_prefix(b"9;4;")? else { return None };
    let percent = match tail {
        [] | [b';'] => None,
        [b';', digits @ ..] if digits.iter().all(u8::is_ascii_digit) => {
            Some(digits.iter().fold(0u32, |n, d| (n * 10 + u32::from(d - b'0')).min(100)) as u8)
        }
        _ => return None,
    };
    Some(Report { state: d - b'0', percent })
}

#[cfg(test)]
mod tests;
