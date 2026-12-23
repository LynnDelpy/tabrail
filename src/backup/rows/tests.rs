//! backup/rows.rs: the states, the order, what a refresh does to the table, the title.
use super::{State, Table};
use crate::backup::parse::parse;

fn table(text: &str) -> Table {
    let (rows, stats) = parse(text);
    let mut t = Table::default();
    t.update(rows, stats, true);
    t
}

fn ids(t: &Table) -> String {
    t.view().iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_four_states_and_no_other() {
    for s in [State::Failed, State::Late, State::Running, State::Ok] {
        assert_eq!(State::parse(s.word()), Some(s));
    }
    for bad in ["", "OK", "pending", "failed ", "dirty"] {
        assert_eq!(State::parse(bad), None, "{bad:?}");
    }
}

#[test]
fn rows_are_failed_late_running_ok_each_oldest_first() {
    let t = table("backup\ta\tn\tr\tok\t300\nbackup\tb\tn\tr\trunning\t100\nbackup\tc\tn\tr\tlate\t900\nbackup\td\tn\tr\tfailed\t500\nbackup\te\tn\tr\tfailed\t200\nbackup\tf\tn\tr\tok\t50\nbackup\tg\tn\tr\tlate\t700\n");
    assert_eq!(ids(&t), "e d g c b f a", "failed e d, late g c, running b, ok f a: the smaller epoch is the older");
}

#[test]
fn a_whole_answer_replaces_the_rows_a_partial_one_updates_and_adds() {
    let mut t = table("backup\ta\tn\tr\tok\t1\nbackup\tb\tn\tr\tfailed\t2\n");
    let (rows, stats) = parse("backup\ta\tn\tr\tfailed\t9\nbackup\tc\tn\tr\tok\t3\nstat\tfailed\tfailed\t2\t\t\n");
    t.update(rows.clone(), stats.clone(), false);
    assert_eq!(ids(&t), "b a c", "kept: b; updated: a (now failed, newer); added: c");
    assert_eq!(t.title(), "2 failed");
    t.update(rows, Vec::new(), true);
    assert_eq!((ids(&t), t.title()), ("a c".to_string(), String::new()), "a whole answer is all there is, its counts too");
}

#[test]
fn the_title_is_the_counts_in_the_sources_order() {
    assert_eq!(table("stat\tok\tok\t2\t\t\nstat\tfailed\tfailed\t1\t\t\n").title(), "2 ok · 1 failed");
    assert_eq!(table("backup\ta\tn\tr\tok\t1\n").title(), "");
}
