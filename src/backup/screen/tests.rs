//! backup/screen.rs: the title, a row, the marked one, the last row and what fits.
use super::screen;
use crate::backup::{parse::parse, rows::{Row, Table}};
use crate::ci::screen::Note;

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

fn lines(r: &[Row], sel: (usize, usize, bool), said: Option<&str>, note: &Note, size: (usize, usize)) -> Vec<String> {
    let mut table = Table::default();
    table.update(r.to_vec(), Vec::new(), true);
    screen(&table.view(), sel, ("1 failed · 2 ok", said), note, size, 10_000).iter().map(|l| plain(l)).collect()
}

const THREE: &str = "backup\ta1\tbackup-a\tdaily, 41 hosts\tfailed\t5000\thttps://boards.example/backup-a\t2 of 41 hosts failed\nbackup\tb1\tbackup-b\tweekly, 3 hosts\trunning\t9800\nbackup\tc1\tbackup-c\tdaily, 12 hosts\tok\t2800\n";

#[test]
fn the_title_then_a_row_each_with_mark_name_state_and_age_and_the_text_where_there_is_room() {
    let l = lines(&rows(THREE), (0, 0, false), None, &Note::Fresh, (80, 7));
    assert_eq!(l.len(), 7);
    assert!(l[0].starts_with("backup  1 failed · 2 ok"), "{:?}", l[0]);
    assert!(l[1].starts_with("  ✗ backup-a  failed   1h  daily, 41 hosts  2 of 41 hosts failed"), "{:?}", l[1]);
    assert!(l[2].starts_with("  ↻ backup-b  running  3m  weekly, 3 hosts"), "{:?}", l[2]);
    assert!(l[3].starts_with("  ✓ backup-c  ok       2h  daily, 12 hosts"), "{:?}", l[3]);
    assert_eq!(l[4..6], ["", ""]);
    assert_eq!(l[6].trim(), "", "nothing stale, nothing more: an empty last row");
}

#[test]
fn in_30_columns_a_row_is_the_mark_the_name_the_state_and_the_age_and_nothing_is_cut_but_the_text() {
    let l = lines(&rows(THREE), (0, 0, true), None, &Note::Fresh, (30, 6));
    assert_eq!(l[1].trim_end(), "❯ ✗ backup-a  failed   1h", "{:?}", l[1]);
    assert_eq!(l[2].trim_end(), "  ↻ backup-b  running  3m");
    assert_eq!(l[3].trim_end(), "  ✓ backup-c  ok       2h");
    assert!(l.iter().all(|x| x.chars().count() <= 29), "{l:?}");
    let long = rows("backup\ta\tbackup-with-a-very-long-name\tr\tok\t100\n");
    assert_eq!(lines(&long, (0, 0, false), None, &Note::Fresh, (30, 4))[1].trim_end(), "  ✓ backup-with-  ok       2h", "a name too long for the room is cut, not the state or the age");
}

#[test]
fn a_late_backup_has_a_mark_of_its_own_and_the_marked_row_has_the_pointer() {
    let r = rows("backup\ta\tbackup-a\tdaily\tlate\t100\nbackup\tb\tbackup-b\tdaily\tok\t100\n");
    let l = lines(&r, (1, 0, true), None, &Note::Fresh, (60, 5));
    assert!(l[1].starts_with("  ◔ backup-a  late"), "{:?}", l[1]);
    assert!(l[2].starts_with("❯ ✓ backup-b  ok"), "{:?}", l[2]);
    assert!(lines(&r, (1, 0, false), None, &Note::Fresh, (60, 5))[2].starts_with("  ✓ backup-b  ok"), "no pointer without the keyboard");
}

#[test]
fn the_last_row_says_stale_with_the_age_or_what_enter_showed() {
    let r = rows(THREE);
    assert!(lines(&r, (0, 0, true), None, &Note::Stale(125), (80, 6))[5].starts_with("stale 2m"));
    let said = "2 of 41 hosts failed · https://boards.example/backup-a";
    assert_eq!(lines(&r, (0, 0, true), Some(said), &Note::Stale(125), (80, 6))[5].trim_end(), said);
}

#[test]
fn rows_without_room_are_counted_on_the_last_row_and_the_scroll_starts_at_the_top_row_in_view() {
    let text: String = (1..=9).map(|i| format!("backup\tb{i}\tbackup-{i}\tr\tok\t{i}\n")).collect();
    let r = rows(&text);
    let l = lines(&r, (0, 0, true), None, &Note::Fresh, (60, 6));
    assert_eq!(l.len(), 6);
    assert!(l[1].contains("backup-1") && l[4].contains("backup-4") && l[5].trim_end().ends_with("+5 more"), "{l:?}");
    assert!(lines(&r, (6, 4, true), None, &Note::Fresh, (60, 6))[1].contains("backup-5"), "from the first row in view");
}

#[test]
fn an_empty_list_says_why_and_a_tiny_panel_keeps_its_title() {
    let none: Vec<Row> = Vec::new();
    for (note, said) in [(Note::Unset, "set @tabrail_backup (README)"), (Note::First, "waiting for the source"),
                         (Note::Down("the command failed"), "no rows yet"), (Note::Fresh, "no backups listed")] {
        let l = lines(&none, (0, 0, false), None, &note, (30, 4));
        assert_eq!(l[1].trim_end(), format!(" {said}"), "the whole line in the 29 columns of a panel of 30");
    }
    assert_eq!(lines(&rows(THREE), (0, 0, false), None, &Note::Fresh, (80, 1)).len(), 1);
    assert!(lines(&rows(THREE), (0, 0, false), None, &Note::Fresh, (80, 0)).is_empty());
}

#[test]
fn a_short_name_in_30_columns_gets_no_cut_of_the_text() {
    let r = rows("backup\ta\tdb\tdaily, 41 hosts\tok\t100\n");
    let at = |w| lines(&r, (0, 0, false), None, &Note::Fresh, (w, 4))[1].clone();
    assert!(at(30).trim_end() == "  ✓ db  ok       2h" && at(60).contains("daily, 41 hosts"), "no cut of the text in 30 columns, it shows whole in 60");
}
