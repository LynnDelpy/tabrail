//! ghost.rs and drag/tab.rs: a tab moved within its own group, all on the lit header in dark, the
//! ghost row in reverse video to its end, and a hand-written Default line drawing Default twice: a tab
//! never put after itself, the row grabbed the one that goes, the ghost under the second header.
use super::{drag, frame, frame_of, text, TREE};
use crate::draw::{tree::Lead, Row};
use crate::drag::Drag;
use crate::ghost::{screen, Spot};
use crate::{groups::Group, head};

const DARK: &str = "\x1b[38;2;30;30;46m";

/// What the release sends for tab `src` put `side` (-a or -b) of tab `to` in EDK.
fn within(src: &str, side: &str, to: &str) -> Vec<String> {
    vec![format!("set -w -t {src} @group 'EDK'"), format!("move-window {side} -s {src} -t {to}"),
         format!("move-window -r -t {src}"), "set-buffer -b sidebar-refresh x".into()]
}

#[test]
fn reorder_within_one_group() {
    let f = frame(&[]); // EDK's header on row 3, e1 (@1) on 4, e2 (@2) on 5
    let (lines, sent) = drag(&f, "@2", &[4]); // under EDK's header: its first tab
    assert_eq!([text(&lines[3]), text(&lines[4])], ["│    e2", "│    e1"]);
    assert_eq!(sent, within("@2", "-b", "@1"));
    let (lines, sent) = drag(&f, "@1", &[5]); // under e2: right after it
    assert_eq!([text(&lines[3]), text(&lines[4])], ["│    e2", "│    e1"]);
    assert_eq!(sent, within("@1", "-a", "@2"));
}

/// Whether every foreground on `line` from its band on is dark, the text as it was.
fn dark(line: &str, was: &str) -> bool {
    let band = &line[line.find("\x1b[48;2;").unwrap_or(0)..];
    band.matches("\x1b[38;2;").count() == band.matches(DARK).count() && band.contains(DARK) && text(line) == text(was)
}

#[test]
fn all_on_the_lit_header_in_dark() {
    let f = frame(&[]);
    let (lines, _) = drag(&f, "@8", &[12]); // under Köniz's ~: name, ▷ and +
    assert!(dark(&lines[9], &f.screen.lines[9]) && lines[9].contains(&format!("{DARK}\x1b[1m")), "{:?}", lines[9]);
    let f = frame(&["Biel"]);
    let (lines, _) = drag(&f, "@8", &[9]); // under folded Biel: its count
    assert!(dark(&lines[7], &f.screen.lines[7]) && lines[7].contains(&format!("{DARK}  1 tab")), "{:?}", lines[7]);
    let g = Group { name: "Köniz".into(), tint: "#402f42".into(), depth: 0 }; // a time, a count and the +
    let (line, ..) = head::row(&g, &Lead::default(), true, 2, Some(("⏸ 31m".into(), "busy")), 32);
    assert!(dark(&head::lit(&line, &g.tint), &line), "{:?}", head::lit(&line, &g.tint));
}

#[test]
fn never_after_itself_with_default_drawn_twice() {
    let f = frame_of(&format!("{TREE}Default - -\n"), &[]);
    assert_eq!(f.screen.rows.iter().filter(|r| matches!(r, Row::Tab(id) if id == "@10")).count(), 2);
    for y in 1..29 {
        let (_, sent) = drag(&f, "@10", &[y]);
        assert!(!sent.iter().any(|c| c.ends_with("-s @10 -t @10")), "row {y}: {sent:?}");
    }
}

#[test]
fn drawn_twice_the_row_grabbed_goes_the_ghost_under_the_header_above_it() {
    let f = frame_of(&format!("{TREE}Default - -\n"), &[]);
    let rows = |pick: fn(&Row) -> bool| f.screen.rows.iter().enumerate().filter(|(_, r)| pick(r)).map(|(i, _)| i).collect::<Vec<_>>();
    let (tab, heads) = (rows(|r| matches!(r, Row::Tab(id) if id == "@10")), rows(|r| matches!(r, Row::Group(g, ..) if g == "Default")));
    // its second row grabbed, under Kunden's header: the first stays
    let mut d = Drag { row: tab[1], col: 5, what: Row::Tab("@10".into()), at: Some(3), x: 5, spot: None };
    let lines: Vec<String> = screen(&f, &mut d).unwrap().0.iter().map(|l| text(l)).collect();
    let mut want: Vec<String> = f.screen.lines.iter().map(|l| text(l)).collect();
    want.remove(tab[1] - 1);
    want.insert(2, "│  h".into());
    assert_eq!(lines, want);
    // Zug's tab (row 17, above both) under the second header: there, that header lit, not the first
    let mut d = Drag { row: 17, col: 5, what: Row::Tab("@8".into()), at: Some(heads[1]), x: 5, spot: None };
    let lines = screen(&f, &mut d).unwrap().0;
    assert_eq!((text(&lines[heads[1] - 1]), d.spot), ("   z".into(), Some(Spot::First("Default".into()))));
    assert!(lines[heads[1] - 2].contains(DARK) && !lines[heads[0] - 2].contains(DARK));
}

#[test]
fn the_ghost_row_stays_in_reverse_video_past_its_own_resets() {
    // a tab row resets at its label's end and again at its status's (row.rs): every reset but the last
    // is followed by another \x1b[7m, else the rest of the row draws plain
    let f = frame(&[]);
    let (lines, _) = drag(&f, "@8", &[12]); // Zug under Köniz's ~, its row the ghost
    let ghost = &lines[11];
    let (_, rest) = ghost.split_once("\x1b[7m").expect("reverse video");
    let tail: Vec<&str> = rest.split("\x1b[0m").collect();
    assert!(tail.len() > 2, "a tab row resets more than once: {ghost:?}");
    for (i, part) in tail.iter().enumerate().skip(1).take(tail.len() - 2) {
        assert!(part.starts_with("\x1b[7m"), "reset {i} of {} not followed by reverse: {ghost:?}", tail.len() - 1);
    }
    assert!(ghost.ends_with("\x1b[0m") && !tail.last().unwrap_or(&"x").contains("\x1b[7m"), "{ghost:?}");
}
