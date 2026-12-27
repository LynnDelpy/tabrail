//! row.rs: what a tab's row reads at a width after a lead, escapes left out.
use super::tab;
use crate::draw::tree::Lead;
use crate::model::{tabs, Tab, FIELDS};

/// A tab named by hand, vim in it, its last command failed with `status`: as model.rs reads it.
fn vim(status: &str) -> Tab {
    let mut f = vec![""; FIELDS.len()];
    for (i, v) in [(0, "@1"), (1, "1"), (2, "abcdefghijklmnop"), (3, "0"), (4, "egov"), (6, "1"), (13, "1"),
                   (14, status), (15, "%1"), (17, "vim"), (18, "/tmp"), (19, "0"), (20, "host")] {
        f[i] = v;
    }
    tabs(&[f.join("\t")]).remove(0)
}

/// A lead of `n` blank columns: a top-level group's tabs have 1, its arrow's.
fn pad(n: usize) -> Lead {
    Lead { pad: n, ..Lead::default() }
}

/// The row as it shows: escape sequences dropped.
fn text(tab_: &Tab, lead: &Lead) -> String {
    let line = tab(tab_, lead, 26, 0);
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            chars.by_ref().find(|&c| c == 'm');
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn the_pad_counts_as_part_of_the_label() {
    let t = vim("1270");
    assert_eq!((t.program.as_str(), t.name.as_str()), ("· vim", "abcdefghijklmnop"));
    // 3 + 8 of the name + " · vim" + " ✗ 1270" = 24: the program stays, the name cut to 10
    assert_eq!(text(&t, &pad(1)), "   abcdefghij · vim ✗ 1270");
    // 3 more: 27 > 26, as the name would keep only 7: the program goes, the name cut to 13
    assert_eq!(text(&t, &pad(4)), "      abcdefghijklm ✗ 1270");
    for n in [1, 2, 4, 10] {
        assert_eq!(text(&t, &pad(n)).chars().count(), 26, "pad {n}");
    }
}

#[test]
fn a_shorter_status_keeps_the_program_one_level_deeper() {
    // " ✗ 127": 3 + 3 + 8 + 1 + 5 + 6 = 26, not more than the width: exactly 8 of the name show
    assert_eq!(text(&vim("127"), &pad(4)), "      abcdefgh · vim ✗ 127");
}

#[test]
fn guides_first_never_cut_then_the_label() {
    let edk = Lead { text: "\x1b[38;2;200;182;83m│".into(), cols: 1, pad: 2 }; // depth 1, no subgroups
    let line = tab(&vim("1270"), &edk, 26, 0);
    assert!(line.starts_with(&format!("{}\x1b[38;2;166;173;200m  ", edk.text)), "{line:?}"); // then the tab's colour
    assert_eq!(text(&vim("1270"), &edk), "│    abcdefgh · vim ✗ 1270"); // 1 + 2 + 2 + 8 + 1 + 5 + 7 = 26
    let bern = Lead { text: "\x1b[38;2;200;182;83m│".into(), cols: 1, pad: 4 }; // depth 2: 28, no program
    assert_eq!(text(&vim("1270"), &bern), "│      abcdefghijkl ✗ 1270");
}

#[test]
fn a_top_level_tab_row_byte_for_byte_as_before_guides() { // baseline 76f52bc's tab(…, 0, 26, 0)
    assert_eq!(tab(&vim("1270"), &pad(1), 26, 0),
               "\x1b[38;2;166;173;200m   abcdefghij\x1b[0m\x1b[38;2;108;112;134m · vim\x1b[38;2;243;139;168m ✗ 1270\x1b[0m");
}

/// A tab as model.rs reads it from `facts` (field index, value), by default the work pane of window 1.
fn made(facts: &[(usize, &str)]) -> Tab {
    let mut f = vec![""; FIELDS.len()];
    for (i, v) in [(0, "@1"), (1, "1"), (2, "abcdefghijklmnop"), (3, "0"), (4, "egov"), (6, "1"), (15, "%1"), (18, "/tmp"), (19, "0"), (20, "host")] {
        f[i] = v;
    }
    for &(i, v) in facts {
        f[i] = v;
    }
    tabs(&[f.join("\t")]).remove(0)
}

/// The rows of a Claude tab, a tab with a timer and a bare tab, byte for byte as the release 2026-12-19 drew them (baseline 1990ee1):
/// a tab without progress must stay what it was.
#[test]
fn rows_without_progress_byte_for_byte_as_before() {
    let claude = made(&[(7, "thinking"), (8, "0"), (17, "claude")]);
    let timer = made(&[(11, "1"), (12, "0"), (17, "make")]);
    let bare = made(&[(17, "zsh")]);
    assert_eq!(tab(&claude, &pad(1), 26, 100),
               "\x1b[38;2;166;173;200m   abcdefghijklmnop\x1b[0m\x1b[38;2;108;112;134m ✳\x1b[38;2;249;226;175m … 1m\x1b[0m");
    assert_eq!(tab(&timer, &pad(1), 26, 100),
               "\x1b[38;2;166;173;200m   abcdefghijk\x1b[0m\x1b[38;2;108;112;134m · make\x1b[38;2;249;226;175m ⏱ 1m\x1b[0m");
    assert_eq!(tab(&bare, &pad(1), 26, 100),
               "\x1b[38;2;166;173;200m   abcdefghijklmnop\x1b[0m\x1b[38;2;108;112;134m       \x1b[38;2;108;112;134m\x1b[0m");
}

mod count; mod idle; mod layout; mod progress; mod wait;
