//! tree.rs: tree-layout.md's Guides block on the user's tree, the last shown subgroup, a folded parent,
//! a flat file (rows as draw.rs puts them, escapes left out); the guides' colour, a narrow sidebar: look.rs.
use super::{walk, Lead};
use crate::groups::{read, subtree};
use crate::model::{tabs, Tab, FIELDS};
use crate::{head, row};
use std::collections::HashSet;

const KUNDEN: &str = "Kunden #4f4821 ✚\n  EDK #5e3f53 ✚\n  ville-fr #52476a ✚\n  Winterthur #415960 ✚\n  \
                      Kath-St.Galle #313d49 ✚\n  Biel #604b49 ✚\n  Köniz #402f42 ✚\n    New #2f364f ✚\n    \
                      Bern #3e4b6b ✚\n  Zug #3a344e ✚\n  FMH #5e4f66 ✚\n  St.Gallen #5e5862 ✚\n";
const GUIDES: &str = "▾ Kunden                     ▷ +\n├ ▾ EDK                      ▷ +\n│    Egov-suite-toolbox se… ✓\n\
│    ~                      ✓\n├ ▾ ville-fr                 ▷ +\n│    Errno 28 No space … ✓ 1m45s\n\
├ ▸ Winterthur ⏸ 31m  1 tab   +\n├ ▸ Biel  1 tab              ▷ +\n├ ▾ Köniz                    ▷ +\n\
│ │  ~                      ✓\n│ ├ ▸ New  1 tab             ▷ +\n│ └ ▾ Bern                   ▷ +\n\
│      ~                    ✓\n└ ▸ St.Gallen  7 tabs        ▷ +"; // tree-layout.md, Köniz and Bern unfolded
const TABS: [(&str, &str); 15] = [("Egov-suite-toolbox", "EDK"), ("~", "EDK"), ("Errno 28", "ville-fr"), ("w", "Winterthur"),
    ("b", "Biel"), ("~", "Köniz"), ("n", "New"), ("~", "Bern"), ("s", "St.Gallen"), ("s", "St.Gallen"),
    ("s", "St.Gallen"), ("s", "St.Gallen"), ("s", "St.Gallen"), ("s", "St.Gallen"), ("s", "St.Gallen")];
const FOLDED: [&str; 4] = ["Winterthur", "Biel", "New", "St.Gallen"];
const TIME: [(&str, &str); 1] = [("Winterthur", "⏸ 31m")];

/// Tab `name` in `group`, named by hand (the first named ❯ is the current one), as model.rs reads it.
fn tab(i: usize, name: &str, group: &str) -> Tab {
    let mut f = vec![""; FIELDS.len()];
    let (id, current) = (format!("@{i}"), if name.starts_with('❯') { "1" } else { "0" });
    for (k, v) in [(0, id.as_str()), (2, name.trim_start_matches('❯')), (3, current), (4, group), (19, "0")] {
        f[k] = v;
    }
    tabs(&[f.join("\t")]).remove(0)
}

/// The rows of `conf`'s tree at `width` as draw.rs makes them: tabs (name, group), the `folded`
/// groups, the `times` (group, label) of timers.
fn raw(conf: &str, list: &[(&str, &str)], folded: &[&str], times: &[(&str, &str)], width: usize) -> Vec<String> {
    let groups = read(conf);
    let tabs: Vec<Tab> = list.iter().enumerate().map(|(i, &(name, group))| tab(i, name, group)).collect();
    let time = |g: &str| times.iter().find(|t| t.0 == g).map(|t| (t.1.into(), if t.1.starts_with('▶') { "busy" } else { "dim" }));
    let n: Vec<usize> = groups.iter().map(|g| tabs.iter().filter(|t| t.group == g.name).count()).collect();
    let keep: Vec<bool> = groups.iter().zip(&n).map(|(g, &n)| n > 0 || time(&g.name).is_some()).collect();
    let folded: HashSet<String> = folded.iter().map(|s| s.to_string()).collect();
    let mut out = vec![];
    for s in walk(&groups, &keep, &folded) {
        let (g, fold) = (&groups[s.group], folded.contains(&groups[s.group].name));
        let count = n[s.group..subtree(&groups, s.group).end].iter().sum();
        out.push(head::row(g, &s.head, fold, count, time(&g.name), width).0);
        out.extend(tabs.iter().filter(|t| !fold && t.group == g.name).map(|t| row::tab(t, &s.tabs, width, 0)));
    }
    out
}

/// `line` as it shows: escape sequences dropped, the start button as ▷.
fn text(line: &str) -> String {
    let mut esc = false; // from \x1b to its m
    let out: String = line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect();
    out.replace(head::START, "▷")
}

/// What this story draws of a row: a header up to its ▷ and +, a tab row up to its name's first word.
fn stem(line: &str) -> String {
    if line.contains(['▾', '▸']) {
        return line.trim_end_matches(['▷', '+', ' ']).into();
    }
    let n = line.chars().take_while(|c| " │├└❯".contains(*c)).count();
    line.chars().take(n).chain(line.chars().skip(n).take_while(|&c| c != ' ')).collect()
}

fn stems(conf: &str, list: &[(&str, &str)], folded: &[&str], times: &[(&str, &str)]) -> Vec<String> {
    raw(conf, list, folded, times, 32).iter().map(|l| stem(&text(l))).collect()
}

#[test]
fn the_tree_draws_the_guides_block() {
    assert_eq!(stems(KUNDEN, &TABS, &FOLDED, &TIME), GUIDES.lines().map(stem).collect::<Vec<_>>());
}

#[test]
fn the_last_shown_subgroup_gets_the_corner_nothing_below_it() { // St.Gallen last, no tab: FMH's └
    assert_eq!(stems(KUNDEN, &[("e", "EDK"), ("❯f", "FMH")], &[], &[]), ["▾ Kunden", "├ ▾ EDK", "│    e", "└ ▾ FMH", "   ❯ f"]);
}

#[test]
fn a_folded_parent_hides_its_tree_and_the_guide_under_its_arrow() {
    let got = stems(KUNDEN, &TABS, &["Winterthur", "Biel", "Köniz", "St.Gallen"], &TIME);
    assert_eq!(got[8..], ["├ ▸ Köniz  3 tabs", "└ ▸ St.Gallen  7 tabs"]);
    let got = stems(KUNDEN, &[("~", "Köniz"), ("❯~", "Bern")], &[], &[]); // unfolded; ❯ one right of Bern's arrow
    assert_eq!(got, ["▾ Kunden", "└ ▾ Köniz", "  │  ~", "  └ ▾ Bern", "     ❯ ~"]);
}

#[test]
fn a_flat_file_has_no_guides() {
    let (conf, list) = ("Website #283147 ◆\nInfra #3b2f2a ▲\n", [("core", "Website"), ("sg", "Infra"), ("❯x", "Default")]);
    let shown = walk(&read(conf), &[true; 3], &HashSet::new());
    let top = Lead { pad: 1, ..Lead::default() }; // the tab rows' blank under the arrow, as before
    assert!(shown.iter().all(|s| s.head == Lead::default() && s.tabs == top));
    assert_eq!(stems(conf, &list, &[], &[]), ["▾ Website", "   core", "▾ Infra", "   sg", "▾ Default", " ❯ x"]);
}

mod look;
