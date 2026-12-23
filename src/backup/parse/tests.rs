//! backup/parse.rs: the format, what is skipped, what is no answer.
use super::{answer, parse};
use crate::backup::rows::State;

const FAKE: &str = "backup\ta1\tbackup-a\tdaily, 41 hosts\tfailed\t1766300000\thttps://boards.example/backup-a\t2 of 41 hosts failed\nbackup\tb1\tbackup-b\tweekly, 3 hosts\trunning\t1766319000\nbackup\tc1\tbackup-c\tdaily, 12 hosts\tok\t1766290000\nstat\tfailed\tfailed\t1\t\t\nstat\tok\tok\t2\t\t\n";

#[test]
fn backups_and_counts_as_the_layout_note_prints_them() {
    let (rows, stats) = parse(FAKE);
    assert_eq!(rows.len(), 3);
    assert_eq!((rows[0].name.as_str(), rows[0].ref_.as_str(), rows[0].state, rows[0].since), ("backup-a", "daily, 41 hosts", State::Failed, 1766300000));
    assert_eq!((rows[0].url.as_str(), rows[0].note.as_str()), ("https://boards.example/backup-a", "2 of 41 hosts failed"));
    assert_eq!((rows[1].state, rows[1].url.as_str(), rows[1].note.as_str()), (State::Running, "", ""), "six fields: no URL, no note");
    assert_eq!(rows[2].state, State::Ok);
    assert_eq!(stats, [("failed".to_string(), "1".to_string()), ("ok".to_string(), "2".to_string())], "in the source's order");
}

#[test]
fn what_is_no_row_is_skipped() {
    let text = "backup\tb1\tn\tr\tfailed\t5\nbackup\tb2\tn\tr\tpending\t5\nbackup\tb3\tn\tr\tFailed\t5\nbackup\tb4\tn\tr\tok\tsoon\nbackup\tb5\tn\tr\tok\t\nbackup\t\tn\tr\tok\t5\nbackup\tb6\tn\tr\nbackup\tb7\tn\tr\tok\nbackup\tb8\tn\tr\tlate\t5\nrepo\tx\tn\tr\tok\t5\n";
    let (rows, _) = parse(text);
    assert_eq!(rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["b1", "b8"], "a state that is none of four, a since that is no number or none, no id, too few fields, another kind");
}

#[test]
fn a_repeated_id_is_dropped_counts_included_and_a_backup_and_a_count_may_share_one() {
    let (rows, stats) = parse("backup\ta\tfirst\tr\tok\t5\nbackup\ta\tsecond\tr\tfailed\t6\nstat\tok\tok\t1\t\t\nstat\tok\tok\t9\t\t\nbackup\tok\tn\tr\tok\t7\n");
    assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["first", "n"], "the first stands");
    assert_eq!(stats, [("ok".to_string(), "1".to_string())]);
}

#[test]
fn extra_fields_are_ignored_and_control_characters_are_dropped() {
    let (rows, _) = parse("backup\ta\x1b[31m1\tback\x07up\tcovers \x1b]0;t\x07x\tok\t5\turl\tnote\textra\tmore\n");
    assert_eq!((rows[0].id.as_str(), rows[0].name.as_str(), rows[0].note.as_str()), ("a[31m1", "backup", "note"));
    assert!(!rows[0].ref_.contains('\x1b'));
}

#[test]
fn lines_and_none_valid_is_no_answer_nothing_printed_is_an_answer_of_none() {
    assert!(answer("<html>503</html>\nservice unavailable\n").is_none());
    assert!(answer("backup\ta\tn\tr\tpending\t5\n").is_none(), "a line that is no row is no answer either");
    assert!(answer("").is_some_and(|(r, s)| r.is_empty() && s.is_empty()));
    assert!(answer("stat\tok\tok\t0\t\t\n").is_some_and(|(r, s)| r.is_empty() && s.len() == 1), "a count alone is an answer");
}

#[test]
fn a_line_that_is_no_row_has_not_taken_its_id() {
    let (rows, stats) = parse("backup\ta\tbad\tr\tpending\t5\nbackup\ta\tgood\tr\tok\t6\nstat\tok\tok\t1\t\t\nstat\tok\tok\t9\t\t\n");
    assert_eq!(rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["good"]);
    assert_eq!(stats, [("ok".to_string(), "1".to_string())]);
}

#[test]
fn an_epoch_with_a_fraction_is_its_seconds_a_note_is_trimmed_and_an_empty_name_is_the_id() {
    let (rows, _) = parse("backup\ta1\t\tr\tok\t1766300000.75\t\t  all fine \nbackup\ta2\tn\tr\tok\t.5\nbackup\ta3\tn\tr\tok\t17.x\n");
    assert_eq!(rows.len(), 1, "a fraction without seconds and a number with a letter are no epoch");
    assert_eq!((rows[0].name.as_str(), rows[0].since, rows[0].note.as_str()), ("a1", 1766300000, "all fine"));
}
