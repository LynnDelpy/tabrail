//! ci/select/act.rs: the same keys in an open run, a run that leaves, Esc and the question.
use super::{keys, log, rows, select};
use crate::ci::open::Open;
use crate::input::keys::Key;
use crate::ci::select::Select;

#[test]
fn in_an_open_run_the_same_keys_act_on_that_run_and_a_move_of_the_selection_takes_the_question_off() {
    let (r, l) = (rows(), log("o"));
    let mut s = select(&l);
    s.open = Some(Open::new(r[1].clone(), None));
    keys(&mut s, &r, vec![Key::Char('c')]);
    assert_eq!(s.ctl.line().as_deref(), Some("stop repo-b main? y/n"), "the open run, not the selected (the first)");
    s.open = None;
    s.follow(&r.iter().collect::<Vec<_>>(), 5);
    keys(&mut s, &r, vec![Key::Char('r')]);
    s.follow(&r.iter().skip(1).collect::<Vec<_>>(), 5);
    assert!(s.ctl.line().as_deref() != Some("restarting repo-a main…") || s.ctl.running(), "a run that left the list moved the selection");
    let _ = std::fs::remove_file(&l);
}

#[test]
fn esc_is_the_questions_key_where_a_c_comes_before_it_even_on_a_grown_page() {
    let s = Select::new(true);
    let (mut k1, mut k2, mut k3) = ([Key::Char('c'), Key::Esc], [Key::Esc, Key::Char('c')], [Key::Esc]);
    s.esc(&mut k1, true);
    s.esc(&mut k2, true);
    s.esc(&mut k3, false);
    assert_eq!((k1, k2, k3), ([Key::Char('c'), Key::Char('\u{1b}')], [Key::Esc, Key::Char('c')], [Key::Char('\u{1b}')]));
}
