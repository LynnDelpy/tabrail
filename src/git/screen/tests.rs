//! git/screen.rs: the title, a row, the marked one, the last row and what fits.
use super::screen;
use crate::ci::screen::Note;
use crate::git::{parse::parse, rows::Row};

fn plain(line: &str) -> String {
    let (mut out, mut chars) = (String::new(), line.chars());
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

fn rows(text: &str) -> Vec<Row> {
    parse(text).0
}

fn lines(r: &[Row], sel: (usize, usize, bool), url: Option<&str>, note: &Note, size: (usize, usize)) -> Vec<String> {
    let refs: Vec<&Row> = r.iter().collect();
    screen(&refs, sel, ("3 PRs · 1 to review", url), note, size, 10_000).iter().map(|l| plain(l)).collect()
}

const THREE: &str = "pr\tp1\trepo-a\t#412 add retry\treview\t9800\thttps://ci.example/412\npr\tp2\trepo-b\t#88 bump\tfailing\t5000\thttps://ci.example/88\nrepo\tr1\tdocs\tmain\tdirty\t2000\t/p/docs\t3 changed, 2 ahead\n";

#[test]
fn the_title_then_a_row_each_with_mark_state_name_text_and_age() {
    let l = lines(&rows(THREE), (0, 0, false), None, &Note::Fresh, (70, 7));
    assert_eq!(l.len(), 7);
    assert!(l[0].starts_with("git  3 PRs · 1 to review"), "{:?}", l[0]);
    assert!(l[1].starts_with("  ◉ review    repo-a  #412 add retry") && l[1].trim_end().ends_with("3m"), "{:?}", l[1]);
    assert!(l[2].starts_with("  ✗ failing   repo-b  #88 bump") && l[2].trim_end().ends_with("1h"), "{:?}", l[2]);
    assert!(l[3].starts_with("  ● dirty     docs    main  3 changed, 2 ahead") && l[3].trim_end().ends_with("2h"), "{:?}", l[3]);
    assert_eq!(l[4..6], ["", ""]);
}

#[test]
fn the_mark_is_on_the_selected_row_only_while_the_panel_holds_the_keyboard() {
    let r = rows(THREE);
    assert!(lines(&r, (1, 0, true), None, &Note::Fresh, (70, 7))[2].starts_with("❯ "));
    assert!(!lines(&r, (1, 0, false), None, &Note::Fresh, (70, 7)).iter().any(|l| l.contains('❯')));
}

#[test]
fn the_last_row_says_stale_and_how_many_rows_have_no_room_or_shows_the_url_or_path() {
    let r = rows(THREE);
    let l = lines(&r, (0, 0, true), None, &Note::Stale(125), (60, 4));
    assert!(l[3].starts_with("stale 2m") && l[3].trim_end().ends_with("+1 more"), "{:?}", l[3]);
    assert_eq!(lines(&r, (2, 0, true), Some("/p/docs"), &Note::Fresh, (60, 4))[3].trim_end(), "/p/docs");
}

#[test]
fn no_rows_one_line_saying_why() {
    let say = |n: &Note| lines(&[], (0, 0, false), None, n, (70, 4)).into_iter().skip(1).find(|l| !l.trim().is_empty()).unwrap_or_default();
    assert!(say(&Note::Unset).contains("@tabrail_git"));
    assert!(say(&Note::First).contains("first refresh"));
    assert!(say(&Note::Fresh).contains("no pull requests"));
}

#[test]
fn no_line_is_wider_than_the_pane_less_its_last_column_and_a_sliver_keeps_its_height() {
    let r = rows(THREE);
    for width in [24, 30, 40, 60, 100] {
        for l in lines(&r, (0, 0, true), None, &Note::Stale(4000), (width, 6)) {
            assert!(l.chars().count() < width, "{width}: {l:?}");
        }
    }
    for (w, h) in [(0, 0), (1, 0), (0, 1), (1, 1), (1, 2), (2, 33), (3, 1), (9, 2)] {
        assert_eq!(lines(&r, (0, 0, true), None, &Note::Fresh, (w, h)).len(), h, "{w}x{h}");
    }
}
