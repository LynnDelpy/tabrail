//! backup/open/screen.rs: the row's line on top, its items, the last row.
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

const TEXT: &str = "backup\tp1\tbackup-a\tdaily, 41 hosts\tfailed\t5000\thttps://boards.example/backup-a\t2 of 41 hosts failed\n\
                    item\ti1\tns-a/data\tp1\tlate\t9000\t\tno success for 40 h\nitem\ti2\tns-b/data\tp1\tfailed\t9500\thttps://boards.example/i2\tbackup job x failed\n\
                    item\ti3\tns-c/logs\tp1\tfailed\t9400\nitem\ti4\tns-d/logs\tp1\trunning\t9900\n";

fn page(text: &str, sel: (usize, usize, bool), said: Option<&str>, note: &Note, size: (usize, usize)) -> Vec<String> {
    let (rows, stats) = parse(text);
    let mut t = Table::default();
    t.update(rows, stats, true);
    let (view, items): (Vec<&Row>, Vec<&Row>) = (t.view(), t.items("p1"));
    screen(view[0], &items, sel, said, note, size, 10_000).iter().map(|l| plain(l)).collect()
}

#[test]
fn the_row_on_top_then_its_items_failed_late_running_each_oldest_first_with_the_note_where_there_is_room() {
    let l = page(TEXT, (0, 0, true), None, &Note::Fresh, (80, 8));
    assert_eq!(l.len(), 8);
    assert!(l[0].starts_with("  ✗ backup-a") && l[0].contains("daily, 41 hosts  2 of 41 hosts failed"), "{:?}", l[0]);
    let col = |line: &str, word: &str| line.find(word).map(|b| line[..b].chars().count());
    assert_eq!(col(&l[0], "failed"), col(&l[1], "failed"), "the backup's line and its items share their columns: the state word at one place");
    assert_eq!(col(&l[0], "daily"), col(&l[2], "backup job"), "and the text where the age ends");
    assert!(l[1].starts_with("❯ ✗ ns-c/logs  failed"), "failed, the older one first: {:?}", l[1]);
    assert!(l[2].starts_with("  ✗ ns-b/data  failed") && l[2].contains("backup job x failed"), "{:?}", l[2]);
    assert!(l[3].starts_with("  ◔ ns-a/data  late") && l[3].contains("no success for 40 h"), "{:?}", l[3]);
    assert!(l[4].starts_with("  ↻ ns-d/logs  running"), "{:?}", l[4]);
    assert!(l[1..5].iter().all(|x| !x.contains("p1")), "an item's ref is its backup's id, not a text: {l:?}");
}

#[test]
fn the_last_row_is_enters_text_else_the_data_state_else_how_to_go_back() {
    let (fresh, said) = (&Note::Fresh, "backup job x failed · https://boards.example/i2");
    assert_eq!(page(TEXT, (0, 0, true), None, fresh, (80, 8))[7].trim_end(), "← back");
    assert_eq!(page(TEXT, (0, 0, true), Some(said), fresh, (80, 8))[7].trim_end(), said);
    assert!(page(TEXT, (0, 0, true), None, &Note::Stale(125), (80, 8))[7].starts_with("stale 2m"));
    assert!(page(TEXT, (0, 0, true), None, fresh, (80, 5))[4].trim_end().ends_with("+1 more"), "three rows in view of four: the count, not the hint");
}

#[test]
fn in_28_and_30_columns_the_items_are_the_mark_the_name_the_state_and_the_age_and_the_rows_line_too() {
    for w in [28, 30] {
        let l = page(TEXT, (1, 0, true), None, &Note::Fresh, (w, 6));
        assert!(l.iter().all(|x| x.chars().count() < w), "{w}: {l:?}");
        assert!(l[2].starts_with("❯ ✗ ns-b/data") && !l[2].contains("backup job"), "{w}: {:?}", l[2]);
        assert!(l[0].starts_with("  ✗ backup-a") && !l[0].contains("daily"), "{w}: the backup's own line is cut like the list's: {:?}", l[0]);
    }
}

#[test]
fn a_row_left_without_items_is_an_empty_page_and_a_tiny_panel_keeps_the_rows_line() {
    let l = page("backup\tp1\tbackup-a\tdaily\tok\t5000\n", (0, 0, true), None, &Note::Fresh, (60, 5));
    assert!(l[0].starts_with("  ✓ backup-a  ok") && l[1].trim_end() == " no problems listed" && l[4].trim_end() == "← back", "{l:?}");
    assert_eq!(page(TEXT, (0, 0, true), None, &Note::Fresh, (60, 1)).len(), 1);
}
