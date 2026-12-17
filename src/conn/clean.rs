//! Text read off the machine that goes to the screen (conn.rs): a command line, the ssh config, a tab's name or an option can hold
//! anything, an ESC among it, and a terminal obeys one. Tabs read as spaces, every other control character is dropped.
pub fn clean(text: &str) -> String {
    text.chars().map(|c| if c == '\t' { ' ' } else { c }).filter(|c| !c.is_control()).collect()
}

#[cfg(test)]
mod tests;
