//! draw/view.rs `follow`: a switch to a tab out of view scrolls it into view by the least, with its group's header where both fit;
//! one in view, a redraw, the pinned dashboard and a tab in a folded group move nothing.
use super::world::{draw, text, world, N};
use crate::draw::Row;

/// The lines of the list drawn with no follow at every offset 0..=max.
fn views(height: usize) -> Vec<Vec<String>> {
    (0..=N - (height - 2)).map(|at| text(&draw(&world(0, false), &[], height, (at, false)))).collect()
}

/// At which offsets a line with `name` is drawn that is no marker's.
fn at(views: &[Vec<String>], name: &str) -> Vec<bool> {
    views.iter().map(|t| t.iter().any(|l| l.contains(name) && !l.contains("more"))).collect()
}

#[test]
fn the_current_tab_is_on_screen_after_a_follow_at_every_offset_by_the_least_with_its_header_where_both_fit() {
    for height in [25, 12, 6, 5, 4] {
        let (w, views) = (height - 2, views(height));
        for cur in 1..=40 {
            let (tab, head) = (at(&views, &format!("t{cur:02}")), at(&views, &format!("g{}", (cur - 1) / 5 + 1)));
            let both: Vec<usize> = (0..tab.len()).filter(|&s| tab[s] && head[s]).collect();
            let wanted: Vec<usize> = if both.is_empty() { (0..tab.len()).filter(|&s| tab[s]).collect() } else { both };
            for at in [0, 1, 7, 20, 31, 32, 53, 400] {
                let (at, s) = (at.min(N - w), draw(&world(cur, false), &[], height, (at, true)));
                let moved = s.view.moved;
                if tab[at] {
                    assert_eq!(moved, None, "{height} high, tab {cur} on screen at {at}");
                    continue;
                }
                let to = moved.unwrap_or_else(|| panic!("{height} high, tab {cur} out of view at {at}: not moved"));
                let best = wanted.iter().map(|w| w.abs_diff(at)).min().unwrap();
                assert!(wanted.contains(&to) && to.abs_diff(at) == best, "{height} high, tab {cur}, {at} to {to}, wanted {wanted:?}");
                assert_eq!(text(&s), text(&draw(&world(cur, false), &[], height, (to, false))), "drawn at the offset it wrote");
            }
        }
    }
}

#[test]
fn a_redraw_never_moves_it_and_a_tab_in_view_leaves_the_offset_alone() {
    let (s, t) = (draw(&world(40, false), &[], 25, (0, false)), draw(&world(3, false), &[], 25, (0, true)));
    assert_eq!((s.view.moved, t.view.moved), (None, None));
    assert!(text(&s).concat().contains("▼") && !text(&s).concat().contains("t40"), "no follow: the tab stays out of view");
}

#[test]
fn one_step_down_from_the_last_visible_tab_is_one_line_further() {
    let (a, b) = (draw(&world(16, false), &[], 25, (0, true)), draw(&world(17, false), &[], 25, (1, true)));
    assert_eq!((a.view.moved, b.view.moved), (Some(1), Some(2)), "t16 sits under the marker, t17 one line below it");
}

#[test]
fn the_pinned_dashboard_and_a_tab_in_a_folded_group_have_no_row_to_follow() {
    assert_eq!(draw(&world(99, true), &[], 25, (30, true)).view.moved, None);
    assert_eq!(draw(&world(38, false), &["g8"], 25, (0, true)).view.moved, None, "t38's group is folded");
}

#[test]
fn a_tab_drawn_twice_is_in_view_while_one_copy_shows() {
    let tab = |n: &str| Row::Tab(n.into());
    let list = [Row::Group("g".into(), None, None), tab("@1"), tab("@2"), tab("@3"), tab("@4"), tab("@5"), tab("@6"), tab("@1")];
    let follow = |at, current| super::super::follow(&list, at, 4, Some(current));
    assert_eq!((follow(0, "@1"), follow(4, "@1")), (None, None), "its first copy shows, its second shows");
    assert_eq!(follow(2, "@1"), Some(0), "neither shows: the first copy and its header come into view");
    assert_eq!(follow(2, "@9"), None, "no such tab");
}

#[test]
fn a_subgroups_tab_brings_its_own_header_not_its_parents() {
    let g = |n: &str| Row::Group(n.into(), None, None);
    let tab = |n: &str| Row::Tab(n.into());
    let list = [g("p"), tab("@1"), g("c"), tab("@2"), tab("@3"), tab("@4"), tab("@5"), tab("@6"), Row::Nothing, g("q"), tab("@7")];
    // five lines with a marker at each end: three rows show; six lines: four
    assert_eq!(super::super::follow(&list, 6, 5, Some("@3")), Some(1), "c's header (2) and its tab (4) come together, the parent's (0) stays out");
    assert_eq!(super::super::follow(&list, 0, 6, Some("@4")), Some(1), "the child's header (2) and a tab three lines below it (5): both fit in four");
    assert_eq!(super::super::follow(&list, 6, 5, Some("@4")), Some(4), "header (2) and tab (5) are four apart: the tab alone, by the least");
}
