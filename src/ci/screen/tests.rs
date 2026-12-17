//! ci/screen.rs: the rows, the times, the last row. Colour sequences are stripped before comparing.
use super::{screen, Note};
use crate::ci::{parse::parse, runs::Run};

fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for e in chars.by_ref() {
                if e == 'm' { break }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn runs(text: &str) -> Vec<Run> {
    parse(text)
}

fn lines(rows: &[Run], sel: (usize, usize, bool), url: Option<&str>, note: &Note, size: (usize, usize)) -> Vec<String> {
    let refs: Vec<&Run> = rows.iter().collect();
    screen(&refs, sel, url, note, size, 1000).iter().map(|l| plain(l)).collect()
}

const THREE: &str = "1\trepo-a\tPR #412\tplan\t808\trunning\thttps://ci.example/1\n2\trepo-b\tmain\t\t940\trunning\thttps://ci.example/2\n\
                     3\trepo-c\tPR #88\taudit\t900\tfailed\thttps://ci.example/3\n";

#[test]
fn a_row_reads_mark_name_branch_stage_and_time_or_result() {
    let l = lines(&runs(THREE), (0, 0, false), None, &Note::Fresh, (60, 6));
    assert_eq!(l.len(), 6);
    assert!(l[0].starts_with("  ⟳  repo-a  PR #412  plan") && l[0].trim_end().ends_with("3m12s"), "{:?}", l[0]);
    assert!(l[1].starts_with("  ⟳  repo-b  main") && l[1].trim_end().ends_with("1m00s"), "{:?}", l[1]);
    assert!(l[2].starts_with("  ✗  repo-c  PR #88   audit") && l[2].trim_end().ends_with("failed"), "{:?}", l[2]);
    assert_eq!(l[3..5], ["", ""]);
}

#[test]
fn the_mark_is_on_the_selected_row_only_while_the_panel_holds_the_keyboard() {
    let rows = runs(THREE);
    assert!(lines(&rows, (1, 0, true), None, &Note::Fresh, (60, 6))[1].starts_with("❯ "));
    assert!(!lines(&rows, (1, 0, false), None, &Note::Fresh, (60, 6)).iter().any(|l| l.contains('❯')));
}

#[test]
fn the_last_row_says_stale_with_the_age_and_how_many_rows_have_no_room() {
    let rows = runs(THREE);
    let l = lines(&rows, (0, 0, false), None, &Note::Stale(125), (40, 3));
    assert_eq!(l.len(), 3);
    assert!(l[2].starts_with("stale 2m") && l[2].ends_with("+1 more"), "{:?}", l[2]);
    assert!(lines(&rows, (0, 1, false), None, &Note::Fresh, (40, 3))[2].ends_with("+1 more"), "scrolled to the end: the one above has no room either");
}

#[test]
fn the_url_takes_the_last_row() {
    let l = lines(&runs(THREE), (0, 0, true), Some("https://ci.example/1"), &Note::Stale(5), (40, 4));
    assert_eq!(l[3].trim_end(), "https://ci.example/1");
}

#[test]
fn no_rows_one_line_saying_why() {
    let say = |n: &Note| lines(&[], (0, 0, false), None, n, (60, 4)).into_iter().find(|l| !l.trim().is_empty()).unwrap_or_default();
    assert!(say(&Note::Unset).contains("@tabrail_ci"));
    assert!(say(&Note::First).contains("first refresh"));
    assert!(say(&Note::Fresh).contains("none finished in the last 15 minutes"));
    assert_eq!(lines(&[], (0, 0, false), None, &Note::Down("the command failed"), (60, 4))[3].trim(), "the command failed");
}

#[test]
fn a_panel_of_one_or_no_row_draws_without_panicking() {
    let rows = runs(THREE);
    for h in 0..3 {
        assert_eq!(lines(&rows, (0, 0, true), None, &Note::Fresh, (30, h)).len(), h);
    }
    assert_eq!(lines(&rows, (0, 0, true), None, &Note::Fresh, (0, 4)).len(), 4);
}

#[test]
fn no_line_is_wider_than_the_pane_less_its_last_column() {
    let rows = runs("1\tvery-long-repository-name\tfeature/a-very-long-branch-name\tlong-workflow-name\t1\trunning\tu\n2\tr\tb\t\t1\tfailed\tu\n");
    for width in [24, 30, 40, 60, 100] {
        for note in [Note::Fresh, Note::Stale(4000), Note::Down("the command did not start")] {
            for l in lines(&rows, (0, 0, true), None, &note, (width, 6)) {
                assert!(l.chars().count() < width, "{width}: {l:?}");
            }
        }
    }
}

#[test]
fn a_sliver_of_a_pane_draws_without_panicking_and_keeps_its_height() {
    let r = runs(THREE);
    for (w, h) in [(0, 0), (1, 0), (0, 1), (1, 1), (1, 2), (2, 33), (3, 1), (9, 2)] {
        for sel in [(0, 0, true), (2, 1, false)] {
            assert_eq!(lines(&r, sel, Some("https://ci.example/1"), &Note::Stale(90), (w, h)).len(), h, "{w}x{h}");
            assert_eq!(lines(&[], sel, None, &Note::Down("the command failed"), (w, h)).len(), h, "{w}x{h}");
        }
    }
}
