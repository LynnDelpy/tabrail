//! What a command's end says on the panel's last row (ctl.rs): its own last line, or that it failed, with its code and the last
//! line of what it printed, or that it timed out. Never a state: the panel reads that off the machine at its next scan.
use super::job::Out;

/// The last line of `text` with something on it, control characters dropped (a terminal obeys an ESC).
fn last(text: &str) -> String {
    let line = text.lines().rev().map(|l| l.chars().map(|c| if c == '\t' { ' ' } else { c }).filter(|c| !c.is_control()).collect::<String>())
        .find(|l| !l.trim().is_empty());
    line.unwrap_or_default().trim().to_string()
}

/// The message for `name` when `out` is an end: none while it waits. Codes 125 to 127 are `timeout`'s own (it could not run
/// the program), and what it printed then names the program: the words say so instead of its line.
pub fn of(name: &str, out: Out) -> Option<String> {
    Some(match out {
        Out::Waiting => return None,
        Out::Timeout => format!("{name}: timed out"),
        Out::Flood => format!("{name}: failed (too much output)"),
        Out::Done(0, text) => Some(last(&text)).filter(|l| !l.is_empty()).unwrap_or_else(|| format!("{name}: done")),
        Out::Done(code @ 125..=127, _) => format!("{name}: failed (code {code}): the command could not run"),
        Out::Done(code, text) => match last(&text) {
            line if line.is_empty() => format!("{name}: failed (code {code})"),
            line => format!("{name}: failed (code {code}): {line}"),
        },
    })
}

#[cfg(test)]
mod tests;
