//! drag.rs, group.rs: a group's row let go where its ghost stood (ghost/group.rs) moves its tree
//! there (tabrail-groups place: the parent or top level, the group to go before or last); let go at
//! its own place, for Default, or with a name tmux's command strings cannot carry, nothing runs.
use super::{group, send};
use crate::drag::group::{drop, home};
use crate::drag::Drag;
use crate::ghost::Spot;
use crate::groups::read;
use std::collections::HashSet;

const TREE: &str = "egov #1 ★\n  St.Gallen #2 ✚\n    Archiv #3 ◆\n  Köniz #4 ✚\n4tw #5 ■\nQ'a #6 ●\n";
const G: &str = "/t/tabrail-groups";
const PLACE: &str = "run-shell -b '/t/tabrail-groups place \"Website\" \"\" \"\"'";

/// The press `drag` holds, moved off its row to row 9 with the spot `spot`: what turn.rs's moves and
/// ghost.rs leave for the release of a dragged group.
pub fn off(drag: &mut Option<Drag>, spot: Spot) {
    let d = drag.as_mut().expect("the press is held");
    d.to(9, 2);
    d.spot = Some(spot);
}

fn spot(parent: Option<&str>, before: Option<&str>) -> Spot {
    Spot::Tree(parent.map(String::from), before.map(String::from))
}

fn cmd(src: &str, parent: &str, before: &str) -> Vec<String> {
    vec![format!("run-shell -b '{G} place \"{src}\" \"{parent}\" \"{before}\"'")]
}

#[test]
fn the_spot_is_the_writer_s_parent_and_the_group_to_go_before() {
    let g = read(TREE);
    for (src, parent, before) in [("4tw", Some("St.Gallen"), None), ("4tw", Some("egov"), Some("Köniz")),
                                  ("Archiv", None, Some("egov")), ("Köniz", None, None),
                                  ("St.Gallen", Some("Köniz"), None), ("Archiv", Some("egov"), Some("Köniz"))] {
        let want = cmd(src, parent.unwrap_or_default(), before.unwrap_or_default());
        assert_eq!(drop(src, Some(&spot(parent, before)), &g, G), want, "{src} into {parent:?} before {before:?}");
    }
}

#[test]
fn its_own_place_is_where_it_is_in_the_file_default_no_sibling_of_anyone() {
    let g = read(TREE);
    for (src, parent, before) in [("egov", None, Some("4tw")), ("St.Gallen", Some("egov"), Some("Köniz")),
                                  ("Köniz", Some("egov"), None), ("Archiv", Some("St.Gallen"), None),
                                  ("4tw", None, Some("Q'a")), ("Q'a", None, None)] { // Q'a: Default is no sibling
        assert_eq!(home(&g, src), Some(spot(parent, before)), "{src}");
        assert!(drop(src, Some(&spot(parent, before)), &g, G).is_empty(), "{src} at its own place");
    }
    assert_eq!(home(&g, "nope"), None);
}

#[test]
fn default_a_missing_group_and_a_name_the_quotes_cannot_carry_send_nothing() {
    let g = read(TREE);
    for (src, s) in [("Default", spot(Some("egov"), None)), ("Default", spot(None, Some("4tw"))),
                     ("nope", spot(None, None)), ("Q'a", spot(Some("egov"), None)),
                     ("4tw", spot(Some("Q'a"), None)), ("4tw", spot(None, Some("Q'a")))] {
        assert!(drop(src, Some(&s), &g, G).is_empty(), "{src} at {s:?}");
    }
    assert!(drop("4tw", None, &g, G).is_empty()); // no spot: the drag never showed one
    assert!(drop("4tw", Some(&Spot::First("egov".into())), &g, G).is_empty()); // a tab's spot
}

#[test]
fn a_drag_from_the_time_moves_the_group_to_where_its_ghost_stood() {
    let (mut drag, none, row) = (None, HashSet::new(), group("Website", false, Some("▶ 12m")));
    assert!(send(&mut drag, (12, 4), &row, false, &none).is_empty());
    off(&mut drag, Spot::Tree(None, None)); // last at top level: Website is the first of the two
    let cmds = send(&mut drag, (2, 9), &group("Infra", false, Some("▶ 3m")), true, &none);
    assert_eq!(cmds, [PLACE]);
    // off its row and back onto the time: the ghost's spot, no toggle (a click never left the row)
    let mut drag = None;
    assert!(send(&mut drag, (12, 4), &row, false, &none).is_empty());
    off(&mut drag, Spot::Tree(None, None));
    drag.as_mut().unwrap().to(4, 12);
    assert_eq!(send(&mut drag, (12, 4), &row, true, &none), [PLACE]);
}
