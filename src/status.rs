//! What a tab shows right of its name. Claude's state comes from the window options its hook writes
//! (@claude, @claude_since, @claude_took, @claude_at), but no hook reports some endings: Esc while
//! Claude streams, and background agents or a shell that outlive the turn. So the session record
//! (record.rs) corrects it, by the "Sidebar override" table of spec-claude-stale-state's
//! state-rules.md: its rows in order, the first match wins, no match leaves the state as written.
//! Display only: nothing here writes an option or a record.
use crate::model::{ago, Tab};

/// Claude in the middle of a turn: the states its hook sets per tool, not done, idle, waiting or failed.
fn working(claude: &str) -> bool {
    matches!(claude, "thinking" | "writing" | "running" | "reading" | "searching" | "delegating")
}

/// (text, kind) right of a tab; kind picks the colour: busy, wait, done, fail, dim.
pub fn status(tab: &Tab, now: i64) -> (String, &'static str) {
    let num = |i: usize| tab.field(i).parse::<i64>().unwrap_or(now);
    let icon = |s: &str| match s {
        "writing" => "✎", "running" => "⚙", "reading" => "◎", "searching" => "⌕",
        "delegating" => "⧉", _ => "…",
    };
    // Claude's state only while claude runs in one of the tab's panes: a crashed Claude leaves its @claude behind
    let claude = if tab.claude_any { tab.field(7) } else { "" };
    if claude == "failed" {   // a turn that ended in an error: no record can contradict it, none runs
        return (format!("✗ {}", tab.field(9)), "fail");
    }
    // record.rs gives 0 for a record that does not say when: then the state shows without a time
    let held = |icon: &str, rt: i64| {
        (if rt > 0 { format!("{icon} {}", ago(now - rt)) } else { icon.to_string() }, "busy")
    };
    // the record only wins where it is newer than the state the hook wrote and has held for 3 s: a
    // record written in the same second as the state, or just now, is the turn itself being reported
    let at = tab.field(24).parse::<i64>().ok();
    let newer = |rt: i64| at.is_some_and(|a| rt > a) && now - rt >= 3;
    if let Some((r, rt)) = tab.record.as_ref().map(|(r, rt)| (r.as_str(), *rt)) {
        match (claude, r) {
            ("done" | "idle", "shell") => return held("⚙ shell", rt),   // PR #54
            // agents it left running; with no time there is no 3 s to wait for either
            ("done" | "idle", "busy") if rt == 0 || now - rt >= 3 => return held("⧉ agents", rt),
            (c, "shell") if (working(c) || c == "waiting") && newer(rt) => return held("⚙ shell", rt),
            (c, "idle") if (working(c) || c == "waiting") && newer(rt) => {
                return ("◇".into(), "dim");   // the turn ended without a hook: Esc while it streamed
            }
            ("waiting", "busy") if newer(rt) => {   // the question was answered and it went on working
                return (format!("… {}", ago(now - num(8))), "busy");
            }
            _ => {}
        }
    }
    match claude {
        "waiting" => return ("● waits".into(), "wait"),
        "done" => return (format!("✓ {}", tab.field(9)), "done"),
        "idle" => return ("◇".into(), "dim"),
        "" => {}
        state => return (format!("{} {}", icon(state), ago(now - num(8))), "busy"),
    }
    own(tab, now)
}

/// What the active pane itself says: a long command's timer, the finished mark, a failed command.
fn own(tab: &Tab, now: i64) -> (String, &'static str) {
    let since = tab.field(12).parse::<i64>().unwrap_or(now);
    if tab.field(11) == "1" && now - since >= 3 {
        return (format!("⏱ {}", ago(now - since)), "busy");
    }
    if tab.field(10) == "1" {
        return ("✓".into(), "done");
    }
    if !tab.field(13).is_empty() && !matches!(tab.field(14), "" | "0") {
        return (format!("✗ {}", tab.field(14)), "fail");
    }
    (String::new(), "dim")
}

/// The sidebar row's status: `status`, except that an idle Claude in a pane that is not the active one gives way to
/// what the active pane has to show (`own`); every other Claude state comes first. The agents panel calls `status`.
pub fn row_status(tab: &Tab, now: i64) -> (String, &'static str) {
    let claude = status(tab, now);
    if claude.0 != "◇" || tab.field(7) != "idle" || tab.field(17) == "claude" {
        return claude;
    }
    Some(own(tab, now)).filter(|o| !o.0.is_empty()).unwrap_or(claude)
}

#[cfg(test)]
mod tests;
