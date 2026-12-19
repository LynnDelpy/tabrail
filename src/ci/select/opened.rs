//! ci/select.rs while a run is open: Esc is its key where the page is not grown, `←` its way back, the arrows its scroll, and
//! what is typed behind an Enter is not for the list.
use super::Select;
use crate::ci::{open::{stage::Stage, Open, ESC}, parse::parse, runs::{Run, State}};
use crate::input::{go::Dir, keys::Key};

fn rows() -> Vec<Run> {
    parse("a\tn\tb\ts\t1\trunning\thttps://ci.example/a\nb\tn\tb\ts\t1\trunning\thttps://ci.example/b\n")
}

/// A panel with the first run open and `stages` stages of which `body` are in view.
fn opened(stages: usize, body: usize) -> (Select, Vec<Run>) {
    let r = rows();
    let mut s = Select::new(true);
    let mut o = Open::new(r[0].clone(), None);
    o.stages = (0..stages).map(|i| Stage { name: format!("s{i}"), state: State::Passed, secs: 1 }).collect();
    o.fit(body);
    s.open = Some(o);
    (s, r)
}

fn input(s: &mut Select, keys: Vec<Key>, r: &[Run]) {
    s.input(keys, &r.iter().collect::<Vec<_>>());
}

#[test]
fn esc_is_the_runs_key_only_where_the_page_is_not_grown_and_a_run_is_open() {
    let (s, _) = opened(0, 5);
    let mut keys = [Key::Down, Key::Esc];
    s.esc(&mut keys, false);
    assert_eq!(keys, [Key::Down, ESC]);
    let mut keys = [Key::Esc];
    s.esc(&mut keys, true);
    assert_eq!(keys, [Key::Esc], "grown: the page's");
    let mut keys = [Key::Esc];
    Select::new(true).esc(&mut keys, false);
    assert_eq!(keys, [Key::Esc], "no run open: left to grown.rs");
}

#[test]
fn left_and_esc_close_the_run_and_a_second_left_in_the_batch_moves_the_keyboard() {
    let (mut s, r) = opened(0, 5);
    input(&mut s, vec![ESC], &r);
    assert!(s.open.is_none() && s.toward.is_none());
    let (mut s, r) = opened(0, 5);
    input(&mut s, vec![Key::Left], &r);
    assert!(s.open.is_none() && s.toward.is_none(), "← is the way back, not a move");
    input(&mut s, vec![Key::Left], &r);
    assert_eq!(s.toward.take(), Some(Dir::Left), "no run open any more: a move");
}

#[test]
fn right_moves_the_keyboard_on_and_the_arrows_scroll_until_an_end() {
    let (mut s, r) = opened(10, 4);
    input(&mut s, vec![Key::Right], &r);
    assert!(s.open.is_some() && s.toward.take() == Some(Dir::Right));
    input(&mut s, vec![Key::ArrowUp], &r);
    assert_eq!(s.toward.take(), Some(Dir::Up), "at the top an arrow up asks to move");
    input(&mut s, vec![Key::ArrowDown; 3], &r);
    assert!(s.toward.is_none() && s.open.as_ref().map(|o| o.top) == Some(3), "three steps down");
    s.open.as_mut().unwrap().fit(4);
    input(&mut s, vec![Key::ArrowDown; 5], &r);
    s.open.as_mut().unwrap().fit(4);
    assert_eq!(s.open.as_ref().map(|o| o.top), Some(6), "the last top: ten stages, four in view");
    input(&mut s, vec![Key::ArrowDown], &r);
    assert_eq!(s.toward.take(), Some(Dir::Down), "at the end an arrow down asks to move");
}

#[test]
fn focus_in_and_out_reach_the_panel_while_a_run_is_open() {
    let (mut s, r) = opened(0, 5);
    input(&mut s, vec![Key::Out], &r);
    assert!(!s.has);
    input(&mut s, vec![Key::In], &r);
    assert!(s.has && s.open.is_some());
}

#[test]
fn what_is_typed_behind_an_enter_is_not_for_the_list() {
    let r = rows();
    let mut s = Select::new(true);
    input(&mut s, vec![Key::Enter, Key::Down, Key::Down], &r);
    assert_eq!((s.at, s.want.take().map(|r| r.id)), (0, Some("a".into())), "a is opened, the mark stays on it");
}
