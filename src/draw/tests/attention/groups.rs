//! look story 7: which folded header a chat marks: its own group's and its ancestors', never another folded group's, and the settings file read once for all of them.
use super::{chat, draw, plain, NEST};
use crate::draw::{Row, Screen};

const TREE3: &str = "g1 #4f4821 ✚\ng2 #2a383b ✚\ng3 #5e3f53 ✚\n";

fn marked(s: &Screen, name: &str) -> bool {
    let at = s.rows.iter().position(|r| matches!(r, Row::Group(n, ..) if n == name)).unwrap();
    plain(&s.lines[at - 1]).contains('●')
}

#[test]
fn a_chat_marks_the_folded_header_of_its_own_group_and_no_other_and_the_file_is_read_once() {
    let world = |s1, s2| [chat(1, "g1", s1, false), chat(2, "g2", s2, false), chat(3, "g3", "idle", true)];
    for (s1, s2, want) in [("waiting", "idle", (true, false)), ("idle", "waiting", (false, true)), ("waiting", "push", (true, true)), ("idle", "idle", (false, false))] {
        let (s, calls) = draw(&world(s1, s2), TREE3, &["g1", "g2"], (26, 12), 0, false);
        assert_eq!(((marked(&s, "g1"), marked(&s, "g2")), calls), (want, usize::from(want != (false, false))), "g1 {s1}, g2 {s2}: each header by its own chat, the file read once for both");
    }
}

#[test]
fn a_folded_parent_is_marked_by_a_chat_in_its_subgroup_and_a_folded_group_after_it_by_its_own() {
    let world = |sub, g2| [chat(1, "sub", sub, false), chat(2, "g2", g2, false), chat(3, "g1", "idle", false), chat(4, "g2", "idle", true)];
    let (s, _) = draw(&world("waiting", "idle"), NEST, &["g1", "g2"], (26, 12), 0, false);
    assert_eq!((marked(&s, "g1"), marked(&s, "g2")), (true, false), "the subgroup's chat: the parent, not the next group");
    let (s, _) = draw(&world("idle", "waiting"), NEST, &["g1", "g2"], (26, 12), 0, false);
    assert_eq!((marked(&s, "g1"), marked(&s, "g2")), (false, true), "a later group's chat: not the parent above it");
}
