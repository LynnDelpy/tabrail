//! Which notifications the hub (hub.rs) passes on to a sidebar. The shown one gets every one. A hidden
//! one gets what shown.rs follows and nothing else: its tab becoming the session's current one, a
//! layout change of its own tab, and a terminal attaching, detaching or switching session (the control
//! clients, the hub's among them, are named client-PID). The rest it would only throw away.

/// What the hub knows of a sidebar: its tab, and whether it takes everything.
pub struct View {
    pub window: String, // @4
    pub shown: bool,
}

pub fn wants(view: &View, line: &str) -> bool {
    if view.shown {
        return true;
    }
    let mut w = line.split(' ');
    match (w.next(), w.next(), w.next()) {
        (Some("%session-window-changed"), _, Some(window)) | (Some("%layout-change"), Some(window), _) => {
            window == view.window
        }
        (Some("%client-session-changed" | "%client-detached"), Some(client), _) => !client.starts_with("client-"),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
