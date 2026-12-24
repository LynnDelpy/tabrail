//! backup/screen.rs: the list lists the backups only, and says `Enter: the N problems` on the last row while the selected backup has items and nothing else wants it.
use super::screen;
use crate::backup::{parse::parse, rows::Table};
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

const TEXT: &str = "backup\ta\tbackup-a\tdaily\tfailed\t5000\nbackup\tb\tbackup-b\tdaily\tlate\t5100\nbackup\tc\tbackup-c\tdaily\tok\t5200\n\
                    item\ti1\tns-a/data\ta\tfailed\t5000\nitem\ti2\tns-b/data\ta\tlate\t5100\nitem\ti3\tns-c/logs\tb\tlate\t5100\nitem\ti4\tns-z\tnone\tfailed\t5000\n";

fn last(at: usize, said: Option<&str>, note: &Note, height: usize) -> (Vec<String>, String) {
    let (rows, stats) = parse(TEXT);
    let mut t = Table::default();
    t.update(rows, stats, true);
    let l: Vec<String> = screen(&t.view(), (at, 0, true), ("", said), note, (80, height), 10_000).iter().map(|l| plain(l)).collect();
    let last = l.last().cloned().unwrap_or_default().trim_end().to_string();
    (l, last)
}

#[test]
fn the_list_is_the_backups_no_item_among_them() {
    let (l, _) = last(0, None, &Note::Fresh, 8);
    assert_eq!(l[1..4].iter().map(|x| x.split_whitespace().find(|w| w.starts_with("backup-")).unwrap()).collect::<Vec<_>>(), ["backup-a", "backup-b", "backup-c"]);
    assert!(l.iter().all(|x| !x.contains("ns-") && !x.contains("i1")), "{l:?}");
}

#[test]
fn the_selected_backup_with_items_says_how_many_problems_and_one_with_none_says_nothing() {
    assert_eq!(last(0, None, &Note::Fresh, 6).1, "Enter: the 2 problems");
    assert_eq!(last(1, None, &Note::Fresh, 6).1, "Enter: the 1 problem");
    assert_eq!(last(2, None, &Note::Fresh, 6).1, "", "ok, no items: nothing");
}

#[test]
fn enters_text_stale_and_more_win_over_the_hint() {
    assert_eq!(last(0, Some("note · https://boards.example/a"), &Note::Fresh, 6).1, "note · https://boards.example/a");
    assert!(last(0, None, &Note::Stale(125), 6).1.starts_with("stale 2m"));
    assert!(last(0, None, &Note::Fresh, 4).1.ends_with("+1 more"), "two rows in view of three");
    assert!(!last(0, None, &Note::Fresh, 4).1.contains("Enter:"));
}
