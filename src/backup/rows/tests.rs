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

fn items(t: &Table, id: &str) -> String {
    t.items(id).iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(" ")
}

const WITH: &str = "backup\ta\tn\tr\tfailed\t100\nbackup\tb\tn\tr\tok\t200\nitem\ti1\tns-a\ta\tlate\t300\nitem\ti2\tns-b\ta\tfailed\t400\nitem\ti3\tns-c\ta\tfailed\t350\nitem\tz1\tns-z\tnone\tfailed\t10\n";

#[test]
fn the_list_is_the_backups_and_a_backups_page_its_items_failed_late_running_each_oldest_first() {
    let t = table(WITH);
    assert_eq!(ids(&t), "a b", "no item in the list");
    assert_eq!(items(&t, "a"), "i3 i2 i1", "failed i3 (older) i2, then late i1");
    assert_eq!(items(&t, "b"), "");
    assert_eq!(t.view().iter().map(|r| r.items).collect::<Vec<_>>(), [3, 0], "the table counts a backup's items for the list");
    assert!(t.items("a").iter().all(|r| r.item && r.items == 0), "an item has no items: the page's Enter says its note and URL, it opens nothing");
}

#[test]
fn an_item_whose_ref_names_no_backup_is_in_no_page_and_counted_by_none() {
    let t = table(WITH);
    assert_eq!(t.view().iter().map(|r| r.items).sum::<usize>(), 3, "z1 belongs to no row");
    assert!(t.view().iter().all(|r| !r.item));
}

#[test]
fn a_backup_and_an_item_may_share_an_id_and_neither_replaces_the_other() {
    let mut t = table("backup\tx\tn\tr\tok\t1\nitem\tx\ti\tx\tfailed\t2\n");
    assert_eq!((ids(&t), items(&t, "x")), ("x".to_string(), "x".to_string()));
    let (rows, stats) = parse("item\tx\ti\tx\tlate\t9\n");
    t.update(rows, stats, false);
    assert_eq!(ids(&t), "x", "the backup stands: a partial answer with the item of its id left it alone");
    assert_eq!(t.items("x")[0].state, State::Late, "the item updated");
}

#[test]
fn a_partial_answer_keeps_the_items_it_did_not_print_and_a_whole_one_is_all_there_is() {
    let mut t = table(WITH);
    let (rows, stats) = parse("item\ti1\tns-a\ta\tfailed\t500\nitem\ti4\tns-d\ta\trunning\t600\n");
    t.update(rows, stats, false);
    assert_eq!((items(&t, "a"), t.view()[0].items), ("i3 i2 i1 i4".to_string(), 4), "i1 updated (now failed, newest of the three), i4 added, i2 and i3 kept");
    let (rows, stats) = parse("backup\ta\tn\tr\tfailed\t100\nitem\ti4\tns-d\ta\trunning\t600\n");
    t.update(rows, stats, true);
    assert_eq!((items(&t, "a"), t.view()[0].items), ("i4".to_string(), 1));
}
