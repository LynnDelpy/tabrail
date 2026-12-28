//! agents/select/review.rs: `r` on the agents panel's selected row (spec chat-gate, story 6): the review of that chat's mark, `tabrail-gate review` (tabrail-gate-review).
use super::{is_pane, Select};
use crate::agents::rows::Entry;
use std::time::{Duration, Instant};

impl Select {
    /// The review of the selected row's chat if it has a mark: tmux runs it for this panel (`-t`), as it runs the move (input/go.rs), and with no client, as the hub's has no screen:
    /// the script finds the terminal showing this panel's window (`#{window_id}`). A row with no mark has none to ask, nor has a second `r` within a second of the last one.
    pub(super) fn review(&mut self, rows: &[Entry], pane: &str, now: Instant) -> Vec<String> {
        let Some(cmd) = rows.get(self.at).and_then(|r| review_cmd(pane, &r.review)) else { return Vec::new() };
        if self.reviewed.is_some_and(|at| now.duration_since(at) < Duration::from_secs(1)) {
            return Vec::new();
        }
        self.reviewed = Some(now);
        vec![cmd]
    }
}

/// The command for a review of `chat`'s mark from the panel `pane`: both panes as tmux names them, as they go into a command line of tmux's.
fn review_cmd(pane: &str, chat: &str) -> Option<String> {
    (is_pane(pane) && is_pane(chat)).then(|| format!("run-shell -b -t {pane} \"#{{@tabrail_dir}}/tabrail-gate review '{chat}' '' '#{{window_id}}'\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_runs_the_script_for_the_panel_with_the_chats_pane_no_client_and_the_panels_window() {
        assert_eq!(review_cmd("%12", "%7").as_deref(), Some("run-shell -b -t %12 \"#{@tabrail_dir}/tabrail-gate review '%7' '' '#{window_id}'\""));
    }

    #[test]
    fn a_row_with_no_mark_and_a_pane_that_is_none_ask_nothing() {
        for (pane, chat) in [("%12", ""), ("", "%7"), ("%12", "%7;kill-server"), ("12", "%7"), ("%12", "7"), ("%1 -t %2", "%7"), ("%12", "%7'")] {
            assert_eq!(review_cmd(pane, chat), None, "{pane:?} {chat:?}");
        }
    }
}
