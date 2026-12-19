//! git/rows.rs: the states of a kind, what a refresh does to the table, the order and the title.
use super::{State, Table};
use crate::git::parse::parse;

fn table(text: &str) -> Table {
    let mut t = Table::default();
    let (rows, stats) = parse(text);
    t.update(rows, stats, true);
    t
}

fn ids(t: &Table) -> String {
    t.view().iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_kind_has_its_own_states() {
    assert_eq!(State::parse("pr", "review"), Some(State::Review));
    assert_eq!(State::parse("pr", "draft"), Some(State::Draft));
    assert_eq!(State::parse("pr", "dirty"), None);
    assert_eq!(State::parse("repo", "diverged"), Some(State::Diverged));
    assert_eq!(State::parse("repo", "review"), None);
    for s in [State::Review, State::Failing, State::Changes, State::Approved, State::Pending, State::Open, State::Draft, State::Dirty, State::Ahead, State::Behind, State::Diverged] {
        assert_eq!(State::parse(if (s as usize) < 7 { "pr" } else { "repo" }, s.word()), Some(s), "{}", s.word());
    }
}

#[test]
fn pull_requests_come_first_by_state_and_repos_after_each_state_oldest_first() {
    let t = table("pr\tp1\tr\t#1\topen\t100\npr\tp2\tr\t#2\treview\t300\npr\tp3\tr\t#3\treview\t200\nrepo\tr1\td\tmain\tahead\t50\nrepo\tr2\td\tmain\tdirty\t400\nrepo\tr3\td\tmain\tdirty\t60\npr\tp4\tr\t#4\tfailing\t10\n");
    assert_eq!(ids(&t), "p3 p2 p4 p1 r3 r2 r1", "review (200, 300), failing, open, then dirty (60, 400), ahead");
}

#[test]
fn a_repeated_id_is_dropped_and_a_failed_command_updates_and_adds_to_the_rows_kept() {
    let mut t = table("pr\ta\tr\t#1\topen\t1\npr\ta\tr\t#1 again\topen\t2\npr\tb\tr\t#2\topen\t3\n");
    assert_eq!(t.view().len(), 2);
    let (rows, stats) = parse("pr\tb\tr\t#2\tapproved\t3\npr\tc\tr\t#3\topen\t4\n");
    t.update(rows, stats, false);
    assert_eq!(ids(&t), "b a c", "b updated, c added, a kept");
    let (rows, stats) = parse("pr\tc\tr\t#3\topen\t4\n");
    t.update(rows, stats, true);
    assert_eq!(ids(&t), "c", "a whole answer is all there is");
}

#[test]
fn a_pull_request_and_a_repo_may_share_an_id() {
    let t = table("pr\tdocs\tr\t#1\topen\t1\nrepo\tdocs\tdocs\tmain\tdirty\t2\nrepo\tdocs\tdocs\tmain\tahead\t3\n");
    assert_eq!(t.view().iter().map(|r| r.state.word()).collect::<Vec<_>>(), ["open", "dirty"], "one of each kind, the first of a repeated one");
}

#[test]
fn the_title_is_the_counts_in_the_sources_order_and_the_newest_stay_when_a_failed_command_sent_none() {
    let mut t = table("stat\t1\tPRs\t3\t\t0\nstat\t2\tto review\t1\t\t0\nstat\t3\tdirty\t2\t\t0\npr\ta\tr\t#1\topen\t1\n");
    assert_eq!(t.title(), "3 PRs · 1 to review · 2 dirty");
    let (rows, stats) = parse("pr\ta\tr\t#1\topen\t1\n");
    t.update(rows, stats, false);
    assert_eq!(t.title(), "3 PRs · 1 to review · 2 dirty");
    t.update(Vec::new(), Vec::new(), true);
    assert_eq!(t.title(), "", "a whole answer with none: none");
}

#[test]
fn all_eleven_states_sort_in_the_documented_order() {
    let words = ["diverged", "behind", "ahead", "dirty", "draft", "open", "pending", "approved", "changes", "failing", "review"];
    let text: String = words.iter().map(|w| format!("{}\t{w}\tn\tx\t{w}\t1\n", if ["diverged", "behind", "ahead", "dirty"].contains(w) { "repo" } else { "pr" })).collect();
    assert_eq!(ids(&table(&text)), "review failing changes approved pending open draft dirty ahead behind diverged");
}

/// What the default source (`tabrail-git/source` of the user's own config repo) printed for a stub gh and two throwaway repos, as it printed it.
const SOURCE: &str = "pr\tuser-a/repo-a#412\trepo-a\t#412 add retry\tfailing\t1765875600\thttps://ci.example/repo-a/pull/412\t
pr\tuser-a/repo-a#409\trepo-a\t#409 docs\tapproved\t1765875600\thttps://ci.example/repo-a/pull/409\t
pr\tuser-a/repo-b#7\trepo-b\t#7 tiny fix\treview\t1765875600\thttps://ci.example/repo-b/pull/7\t
repo\t/home/test/dev/docs\tdocs\tmain\tdirty\t1766000000\t/home/test/dev/docs\t1 changed
repo\t/home/test/dev/tools\ttools\tmain\tahead\t1766000100\t/home/test/dev/tools\t1 ahead
stat\tPRs\tPRs\t2\t\t
stat\tto review\tto review\t1\t\t
stat\tdirty\tdirty\t1\t\t
stat\tahead\tahead\t1\t\t
";

#[test]
fn what_the_default_source_prints_is_five_rows_in_order_under_four_counts() {
    let t = table(SOURCE);
    assert_eq!(ids(&t), "user-a/repo-b#7 user-a/repo-a#412 user-a/repo-a#409 /home/test/dev/docs /home/test/dev/tools");
    assert_eq!(t.title(), "2 PRs · 1 to review · 1 dirty · 1 ahead");
    assert_eq!(t.view().iter().map(|r| (r.url.as_str(), r.note.as_str())).last(), Some(("/home/test/dev/tools", "1 ahead")));
    assert!(crate::git::parse::answer(SOURCE).is_some(), "an answer, not an error page");
}

#[test]
fn a_failed_sources_folders_update_the_rows_and_keep_the_pull_requests_and_the_counts() {
    let mut t = table(SOURCE);
    // the next refresh: gh gave no answer, so the source printed its folders alone, no counts, and exited 1
    let (rows, stats) = parse("repo\t/home/test/dev/docs\tdocs\tmain\tahead\t1766000200\t/home/test/dev/docs\t2 ahead\n");
    t.update(rows, stats, false);
    assert_eq!(ids(&t), "user-a/repo-b#7 user-a/repo-a#412 user-a/repo-a#409 /home/test/dev/tools /home/test/dev/docs");
    assert_eq!(t.title(), "2 PRs · 1 to review · 1 dirty · 1 ahead", "the counts of the last answer stay");
    let docs = t.view().into_iter().find(|r| r.id.ends_with("dev/docs")).unwrap();
    assert_eq!((docs.state.word(), docs.note.as_str()), ("ahead", "2 ahead"), "the folder's row is the new one");
}
