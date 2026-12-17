use super::*;
use crate::corner::state::{parse, Field};

fn plain(s: &str) -> String {
    let (mut out, mut esc) = (String::new(), false);
    for c in s.chars() {
        match (esc, c) { (_, '\x1b') => esc = true, (true, 'm') => esc = false, (false, c) => out.push(c), _ => {} }
    }
    out
}

fn state(n: usize) -> State {
    let mut st = State::new();
    st.items = parse(&(1..=n).map(|i| format!("{:<6}  {:<6}  {:<10}  item {i}", format!("id{i}"), if i == 1 { "high" } else { "normal" }, "tag"))
        .collect::<Vec<_>>().join("\n"));
    st.size = Size::Big;
    st
}

fn shown(st: &mut State, w: usize, rows: usize) -> (Vec<String>, Vec<String>) {
    let (r, m) = grown(st, w, rows);
    (r.iter().map(|x| plain(x)).collect(), m)
}

#[test]
fn the_whole_list_the_selection_marked_and_the_keys_row_last() {
    let mut st = state(3);
    let (rows, menu) = shown(&mut st, 60, 46);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0], format!("❯ ! item 1{}tag", " ".repeat(60 - 4 - 6 - 3)));
    assert!(rows[1].starts_with("    item 2"));
    assert_eq!(rows[3], KEYROW);
    assert_eq!(menu, ["1", "2", "3", "+"]);
}

#[test]
fn the_detail_hangs_under_the_selected_item() {
    let mut st = state(3);
    st.size = Size::Detail;
    st.det = ["me · 2026-12-01 09:00".into(), "a finding".into()];
    let (rows, menu) = shown(&mut st, 60, 46);
    assert_eq!(menu, ["1", "-", "-", "2", "3", "+"]);
    assert_eq!(rows[1].trim(), "me · 2026-12-01 09:00");
    assert_eq!(rows[2].trim(), "a finding");
}

#[test]
fn half_the_window_scrolls_with_the_selection() {
    let mut st = state(40);
    let (rows, _) = shown(&mut st, 60, 46);
    assert_eq!((rows.len(), st.top), (23, 1));
    (st.idx, st.sel) = (30, "id30".into());
    let (rows, _) = shown(&mut st, 60, 46);
    assert!(rows.iter().any(|r| r.starts_with("❯ ")) && rows[22] == KEYROW && st.top == 9);
    st.idx = 1;
    let (rows, _) = shown(&mut st, 60, 46);
    assert!(rows[0].starts_with("❯ ") && st.top == 1);
}

#[test]
fn the_field_shows_its_end_and_a_refusal_the_keys_row_until_the_next_key() {
    let mut st = state(2);
    (st.field, st.txt) = (Some(Field::Add), "a text that is longer than the field of a corner this narrow".into());
    let (rows, _) = shown(&mut st, 30, 46);
    let last = rows.last().unwrap();
    assert!(last.starts_with("  ") && last.ends_with("narrow▌"), "{last}");
    st.msg = "already on the list: x".into();
    let (rows, _) = shown(&mut st, 60, 46);
    assert_eq!(rows.last().unwrap(), "already on the list: x");
}
