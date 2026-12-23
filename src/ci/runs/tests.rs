//! ci/runs.rs: the format, what a refresh does to the table, what shows. Now is 10000 throughout.
use super::{State, Table, KEEP};
use crate::ci::parse::parse;

fn line(id: &str, start: i64, state: &str) -> String {
    format!("{id}\trepo-a\tmain\tplan\t{start}\t{state}\thttps://ci.example/{id}")
}

fn ids(t: &Table, now: i64) -> String {
    t.view(now).iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(" ")
}

fn table(lines: &[String], whole: bool, now: i64, t: &mut Table) {
    t.update(parse(&lines.join("\n")), whole, now);
}

#[test]
fn running_first_the_longest_then_queued_then_failed_then_passed_newest_first() {
    let mut t = Table::default();
    table(&[line("p1", 9500, "passed"), line("f1", 9400, "failed"), line("q", 9000, "queued"), line("r2", 9700, "running"),
            line("r1", 9100, "running"), line("c", 9600, "cancelled"), line("f2", 9800, "failed")], true, 10000, &mut t);
    assert_eq!(ids(&t, 10000), "r1 r2 q f2 f1 c p1");
}

#[test]
fn a_finished_run_stays_a_week_from_the_refresh_that_saw_it_finish() {
    let mut t = Table::default();
    table(&[line("a", 5000, "running")], true, 9000, &mut t);
    table(&[line("a", 5000, "passed")], true, 9500, &mut t);
    assert_eq!(ids(&t, 9500 + KEEP - 1), "a");
    assert_eq!(ids(&t, 9500 + KEEP), "");
    table(&[line("a", 5000, "passed")], true, 9600, &mut t); // seen finished again: the time stays
    assert_eq!(ids(&t, 9500 + KEEP), "");
}

#[test]
fn a_run_first_seen_finished_counts_from_its_start() {
    let mut t = Table::default();
    let now = KEEP + 10000;
    table(&[line("new", now - 500, "failed"), line("old", now - KEEP - 1, "failed")], true, now, &mut t);
    assert_eq!(ids(&t, now), "new");
}

#[test]
fn a_whole_refresh_drops_what_it_lacks_a_partial_one_keeps_it() {
    let mut t = Table::default();
    table(&[line("a", 9000, "running"), line("b", 9100, "running")], true, 9500, &mut t);
    table(&[line("b", 9100, "passed")], false, 9600, &mut t);
    assert_eq!(ids(&t, 9600), "a b");
    assert_eq!(t.view(9600)[1].state, State::Passed);
    table(&[line("b", 9100, "passed")], true, 9700, &mut t);
    assert_eq!(ids(&t, 9700), "b");
}

#[test]
fn an_id_twice_counts_once() {
    let mut t = Table::default();
    table(&[line("a", 9000, "running"), line("a", 9100, "passed")], true, 9500, &mut t);
    assert_eq!(t.view(9500).len(), 1);
}

#[test]
fn a_start_in_the_future_does_not_keep_a_finished_run_for_ever() {
    let mut t = Table::default();
    table(&[line("a", 99999, "failed")], true, 10000, &mut t);
    assert_eq!(ids(&t, 10000 + KEEP - 1), "a");
    assert_eq!(ids(&t, 10000 + KEEP), "");
}

#[test]
fn finished_runs_past_their_week_are_not_kept() {
    let mut t = Table::default();
    table(&[line("a", 9500, "failed")], false, 10000, &mut t);
    table(&[line("b", 10000 + KEEP, "running")], false, 10000 + KEEP + 1000, &mut t);
    assert_eq!(t.view(0).len(), 1, "a is gone from the table, not only from the view");
}
