//! groups.rs: depths by the parent rule, subtrees, parents and the ancestor at a depth.
use super::{ancestor, find, parent, read, subtree};

/// (name, depth) per group read from `conf`, Default included.
fn tree(conf: &str) -> Vec<(String, usize)> {
    read(conf).into_iter().map(|g| (g.name, g.depth)).collect()
}

fn names(list: &[(&str, usize)]) -> Vec<(String, usize)> {
    list.iter().map(|&(n, d)| (n.to_string(), d)).collect()
}

#[test]
fn a_flat_file_is_all_top_level_then_default() {
    let conf = "# a comment  with  words\nWebsite #283147 ◆ ~/src/web\n\nInfra #3b2f2a ▲\nNotes #2a3b2f\n";
    assert_eq!(tree(conf), names(&[("Website", 0), ("Infra", 0), ("Default", 0)]));
    let g = read(conf);
    assert_eq!((g[0].tint.as_str(), g[2].tint.as_str()), ("#283147", "")); // tints from column 2, Default none
}

#[test]
fn the_parent_is_the_nearest_line_above_with_less_whitespace() {
    let conf = "egov #1 ★\n  St.Gallen #2 ✚\n    Archiv #3 ◆\n\n  Köniz #4 ✚\n4tw #5 ■\n";
    assert_eq!(tree(conf), names(&[("egov", 0), ("St.Gallen", 1), ("Archiv", 2), ("Köniz", 1), ("4tw", 0),
                                    ("Default", 0)]));
    // an indented comment is no group: Archiv stays St.Gallen's
    let conf = "egov #1 ★\n  # customers of egov\n  St.Gallen #2 ✚\n\t# x y z\n    Archiv #3 ◆\n";
    assert_eq!(tree(conf), names(&[("egov", 0), ("St.Gallen", 1), ("Archiv", 2), ("Default", 0)]));
    // shallower than its sibling but deeper than the parent: still the parent's
    let conf = "a #1 x\n    b #2 x\n  c #3 x\n   d #4 x\n";
    assert_eq!(tree(conf), names(&[("a", 0), ("b", 1), ("c", 1), ("d", 2), ("Default", 0)]));
}

#[test]
fn a_space_or_a_tab_counts_one() {
    let conf = "a #1 x\n\tb #2 x\n \tc #3 x\n  d #4 x\n";
    assert_eq!(tree(conf), names(&[("a", 0), ("b", 1), ("c", 2), ("d", 2), ("Default", 0)])); // " \t" as "  "
}

#[test]
fn an_indented_line_with_no_shallower_one_above_is_top_level() {
    let conf = "   egov #1 ★\n  St.Gallen #2 ✚\n    Archiv #3 ◆\n";
    assert_eq!(tree(conf), names(&[("egov", 0), ("St.Gallen", 0), ("Archiv", 1), ("Default", 0)]));
}

#[test]
fn a_subtree_runs_to_the_next_group_as_shallow() {
    let g = read("egov #1 ★\n  St.Gallen #2 ✚\n    Archiv #3 ◆\n  Köniz #4 ✚\n4tw #5 ■\n");
    assert_eq!(subtree(&g, 0), 1..4);
    assert_eq!(subtree(&g, 1), 2..3);
    assert_eq!(subtree(&g, 2), 3..3);
    assert_eq!(subtree(&g, 4), 5..5);
    assert_eq!(subtree(&g, 5), 6..6); // Default, last
    let g = read("a #1 x\n  b #2 x\n");
    assert_eq!(subtree(&g, 0), 1..2); // up to Default
}

const TREE: &str = "egov #1 ★\n  St.Gallen #2 ✚\n    Archiv #3 ◆\n  Köniz #4 ✚\n4tw #5 ■\n  Bern #6 ●\n";

#[test]
fn a_parent_is_the_nearest_shallower_group_above() {
    let g = read(TREE);
    let p: Vec<Option<usize>> = (0..g.len()).map(|i| parent(&g, i)).collect();
    assert_eq!(p, [None, Some(0), Some(1), Some(0), None, Some(4), None]); // Default, last: none
}

#[test]
fn an_ancestor_at_a_depth_is_the_group_itself_or_the_one_above_it_there() {
    let g = read(TREE); // egov > St.Gallen > Archiv, egov > Köniz, 4tw > Bern, Default
    for (name, depth, want) in [("Archiv", 2, Some("Archiv")), ("Archiv", 1, Some("St.Gallen")), ("Archiv", 0, Some("egov")),
                                ("Köniz", 0, Some("egov")), ("Bern", 0, Some("4tw")), ("egov", 0, Some("egov")),
                                ("egov", 1, None), ("Default", 0, Some("Default")), ("Default", 1, None)] {
        let i = find(&g, name).unwrap();
        assert_eq!(ancestor(&g, i, depth).map(|a| g[a].name.as_str()), want, "{name} at {depth}");
    }
}
