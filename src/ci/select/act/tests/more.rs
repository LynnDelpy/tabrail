//! ci/select/act.rs: the same keys in an open run, a run that leaves, Esc and the question.
use super::{keys, log, rows, select};
use crate::ci::open::Open;
use crate::input::keys::Key;
use crate::ci::select::Select;

#[test]
fn in_an_open_run_the_same_keys_act_on_that_run_not_on_the_selected_one() {
    let (r, l) = (rows(), log("o"));
    let mut s = select(&l);
    keys(&mut s, &r, vec![Key::Down]); // the second (running) is selected, the first (failed) is open
    s.open = Some(Open::new(r[0].clone(), None));
    keys(&mut s, &r, vec![Key::Char('c')]);
    assert_eq!(s.ctl.line().as_deref(), Some("repo-a main: already failed"), "c asks of the open run, which is over");
    keys(&mut s, &r, vec![Key::Char('r')]);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while s.ctl.running() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(10));
        keys(&mut s, &r, vec![]);
    }
    assert_eq!(std::fs::read_to_string(&l).unwrap_or_default().trim(), "rerun https://ci.example/a");
    let _ = std::fs::remove_file(&l);
}

#[test]
fn a_move_of_the_selection_takes_the_question_off() {
    let (r, l) = (rows(), log("m"));
    let mut s = select(&l);
    keys(&mut s, &r, vec![Key::Down, Key::Char('c')]);
    assert_eq!(s.ctl.line().as_deref(), Some("stop repo-b main? y/n"));
    s.follow(&r.iter().take(1).collect::<Vec<_>>(), 5); // the selected run left the list
    assert!(s.ctl.line().is_none());
}

#[test]
fn esc_is_the_questions_key_where_a_c_comes_before_it_and_the_runs_where_one_is_open() {
    let mut s = Select::new(true);
    let (mut k1, mut k2, mut k3) = ([Key::Char('c'), Key::Esc], [Key::Esc, Key::Char('c')], [Key::Esc]);
    s.esc(&mut k1, true);
    s.esc(&mut k2, true);
    s.esc(&mut k3, false);
    assert_eq!((k1, k2, k3), ([Key::Char('c'), Key::Char('\u{1b}')], [Key::Esc, Key::Char('c')], [Key::Esc]), "no run open, no question: grown.rs's");
    s.open = Some(Open::new(rows().remove(0), None));
    let (mut small, mut grown) = ([Key::Esc], [Key::Esc]);
    s.esc(&mut small, false);
    s.esc(&mut grown, true);
    assert_eq!((small, grown), ([Key::Char('\u{1b}')], [Key::Esc]), "open: the run's key unless the page is grown");
}
