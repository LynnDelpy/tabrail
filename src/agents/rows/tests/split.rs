//! agents/rows.rs lists a split tab whose claude is not in the active pane, as Alt+0 finds it.
use super::super::list;
use crate::model::{tabs, FIELDS};

#[test]
fn a_tab_whose_claude_runs_in_an_inactive_pane_is_a_row() {
    let line = |window: &str, id: &str, command: &str, active: &str| {
        let mut f = vec![String::new(); FIELDS.len()];
        for (i, v) in [(0, window), (1, window), (2, "topic"), (4, "proj"), (6, active), (7, "waiting"), (15, id), (17, command), (19, "0"), (25, "5")] {
            f[i] = v.to_string();
        }
        f.join("\t")
    };
    let both = tabs(&[line("1", "%1", "zsh", "1"), line("1", "%2", "claude", "0"), line("2", "%3", "zsh", "1"), line("2", "%4", "vim", "0")]);
    let rows = list(&both, 1000);
    assert_eq!(rows.len(), 1, "the tab with no claude is none");
    assert_eq!((rows[0].window.as_str(), rows[0].state.as_str()), ("1", "● waits"));
}

#[test]
fn an_idle_claude_in_an_inactive_pane_keeps_its_state_here_where_the_sidebar_row_gives_way_to_the_shell() {
    let line = |id: &str, command: &str, active: &str| {
        let mut f = vec![String::new(); FIELDS.len()];
        for (i, v) in [(0, "1"), (1, "1"), (2, "topic"), (4, "proj"), (6, active), (7, "idle"), (11, "1"), (12, "100"), (15, id), (17, command), (19, "0")] {
            f[i] = v.to_string();
        }
        f.join("\t")
    };
    let tab = tabs(&[line("%1", "make", "1"), line("%2", "claude", "0")]);
    assert_eq!(crate::status::row_status(&tab[0], 1000).0, "⏱ 15m", "the row of that tab");
    assert_eq!((list(&tab, 1000)[0].state.as_str(), list(&tab, 1000)[0].kind), ("◇", "dim"));
}
