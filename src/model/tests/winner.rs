//! model/tab.rs: the pane a split tab's record and a jump into it go by while two or more Claudes run (`@claude_multi`, the hook's
//! flag), and the single-Claude and one-pane cases, which stay as they were.
use super::{one, pane};

const MULTI: usize = 28;

fn claude(win: &str, id: &str, flag: &str) -> String {
    pane(win, id, false, "claude", &[(MULTI, flag)])
}
fn shell(win: &str, id: &str, flag: &str) -> String {
    pane(win, id, true, "zsh", &[(MULTI, flag)])
}

#[test]
fn two_claudes_and_a_flag_that_names_one_of_them_use_its_pane() {
    for flag in ["%1", "%2"] {
        let t = one(&[claude("1", "%1", flag), claude("1", "%2", flag), shell("1", "%3", flag)]);
        assert_eq!((t.record_pane(), t.jump_pane()), (flag, flag), "the winner's record and the winner's pane, not the first");
    }
}

#[test]
fn a_flag_that_names_no_claude_of_this_tab_names_nothing() {
    for flag in ["", "%9", "%3", "1", "@1"] {   // none, another window's pane, a shell, no pane id
        let t = one(&[claude("1", "%1", flag), claude("1", "%2", flag), shell("1", "%3", flag)]);
        assert_eq!(t.record_pane(), "", "no record fits a window of two Claudes whose winner is unknown ({flag:?})");
        assert_eq!(t.jump_pane(), "%1", "the first pane that runs claude ({flag:?})");
    }
}

#[test]
fn one_claude_ignores_the_flag_and_a_tab_of_one_pane_jumps_nowhere() {
    let t = one(&[claude("1", "%1", "%2"), shell("1", "%3", "%2")]);
    assert_eq!((t.record_pane(), t.jump_pane()), ("%1", "%1"), "a stale flag does not move the only Claude's record");
    let t = one(&[pane("1", "%1", true, "claude", &[])]);
    assert_eq!((t.record_pane(), t.jump_pane()), ("%1", ""), "a tab of one pane: the jump is as it was");
    let t = one(&[pane("1", "%1", false, "zsh", &[]), shell("1", "%2", "")]);
    assert_eq!((t.record_pane(), t.jump_pane()), ("%2", ""), "no Claude: the active pane's record, nowhere to jump");
}

#[test]
fn the_flag_of_another_window_is_never_a_pane_of_this_one() {
    let other = pane("2", "%5", true, "claude", &[(MULTI, "%5")]);   // a Claude of window 2, in the same reply
    let t = crate::model::tabs(&[claude("1", "%1", "%5"), claude("1", "%2", "%5"), other]);
    assert_eq!((t.len(), t[0].jump_pane(), t[0].record_pane()), (2, "%1", ""));
}
