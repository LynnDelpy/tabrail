use super::*;

/// A line as tabrail-todo list prints it: id, level, tag, text in columns of 6, 6 and 10.
fn line(id: &str, level: &str, tag: &str, text: &str) -> String {
    format!("{id:<6}  {level:<6}  {tag:<10}  {text}")
}

fn grown(list: &[(&str, &str, &str, &str)]) -> State {
    let mut st = State::new();
    st.items = parse(&list.iter().map(|(a, b, c, d)| line(a, b, c, d)).collect::<Vec<_>>().join("\n"));
    st.size = Size::Big;
    st
}

#[test]
fn a_line_is_cut_into_its_columns() {
    let items = parse(&line("a1b2c3", "high", "Köniz", "renew the token  "));
    assert_eq!((items[0].key.as_str(), items[0].level.as_str(), items[0].tag.as_str()), ("a1b2c3", "high", "Köniz"));
    assert_eq!((items[0].text(), items[0].raw.as_str()), ("renew the token", "renew the token  "));
}

#[test]
fn a_line_typed_by_hand_is_addressed_by_its_text() {
    let items = parse(&line("-", "normal", "-", "a line Lynn typed"));
    assert_eq!(items[0].key, "a line Lynn typed");
}

#[test]
fn the_selection_stays_with_its_item_while_the_list_changes_under_it() {
    let mut st = grown(&[("aaaaaa", "normal", "t", "one"), ("bbbbbb", "normal", "t", "two")]);
    (st.idx, st.sel) = (2, "bbbbbb".into());
    st.items = parse(&format!("{}\n{}\n{}", line("cccccc", "high", "t", "new"), line("aaaaaa", "normal", "t", "one"),
                              line("bbbbbb", "normal", "t", "two")));
    st.pick();
    assert_eq!((st.idx, st.sel.as_str()), (3, "bbbbbb"));
}

#[test]
fn an_item_gone_leaves_the_row_it_held_clamped_to_the_list() {
    let mut st = grown(&[("aaaaaa", "normal", "t", "one"), ("bbbbbb", "normal", "t", "two")]);
    (st.idx, st.sel) = (2, "bbbbbb".into());
    st.items.pop();
    st.pick();
    assert_eq!((st.idx, st.sel.as_str()), (1, "aaaaaa"));
}

#[test]
fn the_selection_moves_only_in_the_grown_block_and_never_under_a_field() {
    let mut st = grown(&[("aaaaaa", "normal", "t", "one"), ("bbbbbb", "normal", "t", "two")]);
    st.idx = 1;
    st.pick();
    st.step(1);
    assert_eq!((st.idx, st.sel.as_str()), (2, "bbbbbb"));
    st.step(5);
    assert_eq!(st.idx, 2, "never past the last");
    st.field = Some(Field::Add);
    st.step(-1);
    assert_eq!(st.idx, 2, "not under an open field");
    st.field = None;
    st.size = Size::Small;
    st.step(-1);
    assert_eq!(st.idx, 2, "not while small");
}
