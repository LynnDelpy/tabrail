//! draw.rs's `changes`, moved out to make room for the agents block (block.rs): what to write to put new lines on screen.
/// What to write to turn `shown` into `lines`: only the lines that differ, so a menu tmux shows
/// over the sidebar is not painted over by lines that stayed the same. The cursor is left at home
/// after a write: a pane that loses rows then takes the ones below the cursor away instead of
/// moving them into the history the sidebar's pane keeps empty (src/main.rs).
pub fn changes(shown: &mut Vec<String>, lines: Vec<String>) -> String {
    let mut text = String::new();
    if shown.len() != lines.len() {
        shown.clear();
        text.push_str("\x1b[2J");
    }
    for (i, line) in lines.iter().enumerate() {
        if shown.get(i) != Some(line) {
            text += &format!("\x1b[{};1H{line}\x1b[K", i + 1);
        }
    }
    *shown = lines;
    if !text.is_empty() { text.push_str("\x1b[H"); }
    text
}
