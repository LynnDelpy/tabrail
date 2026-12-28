//! drag.rs: a click on a line of the agents block (draw/block.rs, drag/agent.rs) shows its tab and gives the keyboard to its Claude; an entry is no drag and no drop target.
use super::{left, Drag, P};
use crate::draw::Row;
use crate::{input::Click, model::{tabs, Tab, FIELDS}};
use std::collections::HashSet;

/// Window @1 of one pane (%1), @2 of two: %7 runs claude, %8 a shell and is active, @3 of two Claudes (%9, %10) with the hook's flag naming the second, @4 and @5 of one whose pane id is no id (`%1;x`, `%`).
fn world() -> Vec<Tab> {
    let line = |win: &str, pane: &str, command: &str, (active, multi): (&str, &str)| {
        let mut f = vec![String::new(); FIELDS.len()];
        for (i, v) in [(0, win), (1, &win[1..]), (2, "w"), (6, active), (15, pane), (17, command), (19, "0"), (crate::model::MULTI, multi)] {
            f[i] = v.to_string();
        }
        f.join("\t")
    };
    tabs(&[line("@1", "%1", "claude", ("1", "")), line("@2", "%7", "claude", ("0", "")), line("@2", "%8", "zsh", ("1", "")), line("@3", "%9", "claude", ("1", "%10")),
           line("@3", "%10", "claude", ("0", "%10")), line("@4", "%1;x", "claude", ("1", "")), line("@5", "%", "claude", ("1", ""))])
}

/// A press on `down` and a release on `up` of row 4 (the pointer on row 9 between them if `moved`), what the press sent and what the release did.
fn click(down: &Row, up: &Row, moved: bool) -> (Vec<String>, Vec<String>) {
    let (mut drag, ts) = (None, world());
    let c = |release, row| Click { right: false, release, motion: false, col: 5, row, with_in: false };
    let pressed = left(&c(false, 4), Some(down), &ts, &[], &HashSet::new(), &P, &mut drag);
    assert!(matches!(&drag, Some(Drag { what, .. }) if std::mem::discriminant(what) == std::mem::discriminant(down)), "the press holds its row");
    if moved {
        drag.as_mut().unwrap().to(9, 5);
    }
    let sent = left(&c(true, if moved { 9 } else { 4 }), Some(up), &ts, &[], &HashSet::new(), &P, &mut drag);
    assert!(drag.is_none(), "the release ends it");
    (pressed, sent)
}

fn agent(id: &str) -> Row {
    Row::Agent(id.into())
}

#[test]
fn a_press_and_release_on_a_line_shows_the_tab_and_gives_the_keyboard_to_its_claude() {
    assert_eq!(click(&agent("@2"), &agent("@2"), false), (vec![], vec!["select-window -t @2".to_string(), "select-pane -Z -t %7".into()]), "the Claude pane of a split tab, not the active one");
    assert_eq!(click(&agent("@1"), &agent("@1"), false).1, ["select-window -t @1", "select-pane -Z -t %1"], "a tab of one pane too: its window may remember the sidebar as active");
    assert!(click(&agent("@9"), &agent("@9"), false).1.is_empty(), "no such tab");
    assert_eq!(click(&agent("@3"), &agent("@3"), false).1, ["select-window -t @3", "select-pane -Z -t %10"], "two Claudes: the winner the hook names, not the first or the active one");
    assert_eq!(click(&agent("@4"), &agent("@4"), false).1, ["select-window -t @4"], "a pane id that is no `%N` is never put into a command");
    assert_eq!(click(&agent("@5"), &agent("@5"), false).1, ["select-window -t @5"], "a `%` with no number is no pane id either");
    assert_eq!(click(&agent("@2"), &agent("@2"), true).1, click(&agent("@2"), &agent("@2"), false).1, "a press let go on the entry's own line, a note's too, is the click");
}

#[test]
fn a_press_that_left_its_line_is_no_click_and_a_line_is_no_drop_target() {
    for (down, up) in [(agent("@2"), agent("@1")), (agent("@2"), Row::Tab("@1".into())), (agent("@2"), Row::Nothing), (Row::Tab("@1".into()), agent("@2")),
                       (Row::Group("Default".into(), None, None), agent("@2")), (Row::Tab("@1".into()), agent("@1"))] {
        assert!(click(&down, &up, true).1.is_empty(), "{:?}", std::mem::discriminant(&down));
    }
    assert!(click(&Row::Tab("@2".into()), &agent("@2"), false).1.is_empty(), "let go on an entry without moving off the row: nothing");
}

#[test]
fn a_release_with_no_motion_event_is_the_press_click_wherever_it_lands() {
    // a pointer that crossed cells sent motion events (Drag::to), so none came means it did not leave: the press decides, as a tab's press does
    assert_eq!(click(&agent("@2"), &agent("@1"), false).1, ["select-window -t @2", "select-pane -Z -t %7"]);
    assert_eq!(click(&Row::Tab("@2".into()), &Row::Tab("@1".into()), false).1, ["select-window -t @2"]);
}
