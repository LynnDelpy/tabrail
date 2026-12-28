//! agents/rows.rs: the order of the rows and what one reads. Now is 1000 throughout.
use super::{line, list, none, screen, widths, Entry, WAITS};
use crate::{model::{tabs, Tab, FIELDS}, status::status};

/// A tab: window INDEX named NAME in group GROUP, whose content pane runs COMMAND with @claude STATE
/// (written at 900, `2m` took, working since 700) and @claude_waits WAITS (empty: unset).
fn tab(index: u32, name: &str, command: &str, state: &str, waits: &str) -> Tab {
    let mut f = vec![String::new(); FIELDS.len()];
    let id = format!("@{index}");
    let pane = format!("%{index}");
    for (i, v) in [(0, id.as_str()), (1, &index.to_string()), (2, name), (4, "proj"), (6, "1"), (7, state), (8, "700"),
                   (9, "2m"), (15, pane.as_str()), (17, command), (19, "0"), (24, "900"), (25, waits)] {
        f[i] = v.to_string();
    }
    tabs(&[f.join("\t")]).remove(0)
}

fn names(rows: &[Entry]) -> String {
    rows.iter().map(|e| e.topic.as_str()).collect::<Vec<_>>().join(" ")
}

#[test]
fn waiting_longest_then_done_or_failed_oldest_then_working_then_idle() {
    let all = [tab(1, "idle", "claude", "idle", "50"), tab(2, "busy", "claude", "thinking", "100"),
               tab(3, "done", "claude", "done", "600"), tab(4, "waits2", "claude", "waiting", "800"),
               tab(5, "fail", "claude", "failed", "300"), tab(6, "waits5", "claude", "waiting", "700"),
               tab(7, "shell", "zsh", "waiting", "1")];
    assert_eq!(names(&list(&all, 1000)), "waits5 waits2 fail done busy idle");
}

#[test]
fn no_waits_is_last_of_its_tier_and_ties_go_by_window_index() {
    let all = [tab(1, "a", "claude", "waiting", ""), tab(2, "b", "claude", "waiting", "x"), tab(9, "c", "claude", "waiting", "500"),
               tab(10, "d", "claude", "waiting", "500"), tab(3, "e", "claude", "waiting", "400")];
    assert_eq!(names(&list(&all, 1000)), "e c d a b");
}

#[test]
fn a_row_says_what_the_sidebar_says() {
    let all = [tab(1, "w", "claude", "waiting", "1"), tab(2, "d", "claude", "done", "2"), tab(3, "b", "claude", "writing", "3")];
    let rows = list(&all, 1000);
    let said: Vec<(String, &str)> = all.iter().map(|t| status(t, 1000)).collect();
    assert_eq!(said, [("● waits".to_string(), "wait"), ("✓ 2m".to_string(), "done"), ("✎ 5m".to_string(), "busy")]);
    assert_eq!(rows.iter().map(|e| (e.state.clone(), e.kind)).collect::<Vec<_>>(), said);
}

#[test]
fn the_records_correction_moves_a_row_to_where_it_reads() {
    let mut done = tab(1, "d", "claude", "done", "1"); // finished, but agents of its own still run
    done.record = Some(("busy".into(), 900));
    let all = [done, tab(2, "w", "claude", "waiting", "9")];
    let rows = list(&all, 1000);
    assert_eq!((names(&rows), rows[1].state.as_str()), ("w d".to_string(), "⧉ agents 1m"));
}

#[test]
fn a_row_is_marked_cut_and_coloured_by_its_state() {
    let rows = list(&[tab(1, "a topic that is long", "claude", "waiting", "1")], 1000);
    let plain = |s: String| { // escape sequences dropped
        let (mut out, mut it) = (String::new(), s.chars());
        while let Some(c) = it.next() { if c == '\x1b' { it.by_ref().find(|&c| c == 'm'); } else { out.push(c); } }
        out
    };
    let w = widths(&rows, 40);
    assert_eq!(w, (7, 4));
    assert_eq!(plain(line(&rows[0], true, w, 39, false)), "❯ ● ● waits  proj  a topic that is long");
    assert_eq!(plain(line(&rows[0], false, w, 39, false)), "  ● ● waits  proj  a topic that is long");
    assert_eq!(plain(line(&rows[0], true, w, 26, false)), "❯ ● ● waits  proj  a topic");
    assert!(line(&rows[0], false, w, 39, false).contains("\x1b[38;2;243;139;168m"), "waiting reads red, as in the sidebar");
    assert_eq!(widths(&rows, 12), (4, 3), "a narrow panel: the state a third, the group a quarter");
    assert!(plain(none()).contains("no claude"));
    let at = |has| screen(&rows, (0, 0, has), (40, 3), false).into_iter().map(plain).collect::<Vec<_>>();
    assert_eq!((at(true), at(false)), (["❯ ● ● waits  proj  a topic that is long", "", ""].map(String::from).to_vec(),
                                       ["  ● ● waits  proj  a topic that is long", "", ""].map(String::from).to_vec()));
    assert_eq!(screen(&[], (0, 0, true), (40, 2), false).len(), 2);
}

#[test]
fn the_fields_it_reads_by_number_are_where_it_expects() {
    assert_eq!((FIELDS[WAITS], FIELDS[17]), ("@claude_waits", "pane_current_command"));
}

#[test]
fn control_characters_never_reach_the_screen() {
    let mut t = tab(1, "x\x1b]52;c;AAAA\x07y\u{9b}z", "claude", "waiting", "1");
    t.group = "g\x1b[2Jh".into();
    let rows = list(&[t], 1000);
    assert_eq!((rows[0].topic.as_str(), rows[0].group.as_str()), ("x]52;c;AAAAyz", "g[2Jh"));
    assert!(!screen(&rows, (0, 0, true), (60, 2), false).concat().replace("\x1b[", "").contains('\x07'));
}

#[test]
fn a_sliver_of_a_pane_draws_without_panicking_and_keeps_its_height() {
    let rows = list(&[tab(1, "topic", "claude", "waiting", "1"), tab(2, "other", "claude", "done", "2")], 1000);
    for (w, h) in [(0, 0), (1, 0), (0, 1), (1, 1), (1, 2), (2, 33), (3, 1), (9, 2)] {
        assert_eq!(screen(&rows, (1, 0, true), (w, h), false).len(), h, "{w}x{h}");
        assert_eq!(screen(&[], (0, 0, false), (w, h), false).len(), h, "{w}x{h}");
    }
}
mod marks; mod review; mod split; mod wait;
