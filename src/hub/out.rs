//! What tmux says to the hub (hub.rs) over its control connection, as events.
use crate::control::Event;
use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc::Sender;

/// Replies to our commands are %begin … %end blocks flagged 1 (the attach itself is flagged 0);
/// every other line starting with % is a notification.
pub fn read(out: impl Read, events: Sender<Event>) {
    let (mut ours, mut theirs) = (None::<Vec<String>>, false);
    for line in BufReader::new(out).lines().map_while(Result::ok) {
        let end = line.starts_with("%end ") || line.starts_with("%error ");
        if end && ours.is_some() {
            let _ = events.send(Event::Reply(ours.take().unwrap_or_default()));
        } else if let Some(lines) = ours.as_mut() {
            lines.push(line);
        } else if theirs {
            theirs = !end;
        } else if line.starts_with("%begin ") {
            (ours, theirs) = if line.ends_with(" 1") { (Some(vec![]), false) } else { (None, true) };
        } else if line.starts_with("%exit") {
            break;
        } else if line.starts_with('%') && events.send(Event::Note(line)).is_err() {
            return;
        }
    }
    let _ = events.send(Event::Gone);
}
