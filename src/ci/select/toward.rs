//! ci/select.rs: the keys that ask for another panel (input/go.rs) and what is typed behind them.
use super::Select;
use crate::ci::{parse::parse, runs::Run};
use crate::input::{go::Dir, keys::Key};

fn rows(ids: &[&str]) -> Vec<Run> {
    parse(&ids.iter().map(|i| format!("{i}\tn\tb\ts\t1\trunning\thttps://ci.example/{i}\n")).collect::<String>())
}

fn input(s: &mut Select, keys: Vec<Key>, r: &[Run]) {
    s.input(keys, &r.iter().collect::<Vec<_>>());
}

#[test]
fn the_arrows_ask_past_the_ends_and_j_and_k_never_do() {
    let (r, mut s) = (rows(&["a", "b"]), Select::new(true));
    input(&mut s, vec![Key::ArrowUp], &r);
    assert_eq!(s.toward.take(), Some(Dir::Up), "up from the first row");
    input(&mut s, vec![Key::Up, Key::Down, Key::Down], &r);
    assert!(s.toward.is_none() && s.at == 1, "j and k and the wheel stay, at the last row too");
    input(&mut s, vec![Key::ArrowUp, Key::ArrowDown], &r);
    assert!(s.toward.is_none() && s.at == 1, "an arrow steps while there is a row to step to (down to 0, up to 1)");
    input(&mut s, vec![Key::ArrowDown], &r);
    assert_eq!((s.toward.take(), s.at), (Some(Dir::Down), 1));
    input(&mut s, vec![Key::Left], &r);
    assert_eq!((s.toward.take(), s.at), (Some(Dir::Left), 1), "sideways at once");
}

#[test]
fn with_no_rows_both_arrows_ask() {
    let mut s = Select::new(true);
    input(&mut s, vec![Key::ArrowUp], &[]);
    assert_eq!(s.toward.take(), Some(Dir::Up));
    input(&mut s, vec![Key::ArrowDown], &[]);
    assert_eq!(s.toward.take(), Some(Dir::Down));
    input(&mut s, vec![Key::Down, Key::Up], &[]);
    assert!(s.toward.is_none());
}

#[test]
fn what_is_typed_behind_a_move_is_not_for_this_panel_and_the_first_move_stands() {
    let (r, mut s) = (rows(&["a", "b", "c"]), Select::new(true));
    input(&mut s, vec![Key::Right, Key::Down, Key::Enter, Key::Left], &r);
    assert!(s.toward.take() == Some(Dir::Right) && s.at == 0 && s.want.is_none(), "no step, nothing to open, the second move lost");
    input(&mut s, vec![Key::Right, Key::Out, Key::In], &r);
    assert!(s.toward.take().is_some() && s.has, "the focus pair behind it still counts");
}
