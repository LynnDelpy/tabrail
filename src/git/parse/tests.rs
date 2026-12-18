//! git/parse.rs: the format, what is skipped, what is no answer.
use super::{answer, parse};
use crate::git::rows::State;

#[test]
fn a_pr_a_repo_and_a_count() {
    let (rows, stats) = parse("pr\tp1\trepo-a\t#412 add retry\treview\t1000\thttps://ci.example/pr/412\t\nrepo\tr1\trepo-b\tmain\tdirty\t2000\t/home/lde/Dev/repo-b\t3 changed, 2 ahead\nstat\t1\tPRs\t3\t\t0\n");
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].name.as_str(), rows[0].ref_.as_str(), rows[0].state, rows[0].since), ("repo-a", "#412 add retry", State::Review, 1000));
    assert_eq!((rows[0].url.as_str(), rows[0].note.as_str()), ("https://ci.example/pr/412", ""));
    assert_eq!((rows[1].url.as_str(), rows[1].note.as_str()), ("/home/lde/Dev/repo-b", "3 changed, 2 ahead"));
    assert_eq!(stats, [("PRs".to_string(), "3".to_string())]);
}

#[test]
fn what_is_no_row_is_skipped() {
    let text = "pr\tp1\tr\t#1\topen\t5\nbranch\tx\tr\tm\tdirty\t5\npr\tp2\tr\t#2\tdirty\t5\nrepo\tr1\td\tm\treview\t5\npr\t\tr\t#3\topen\t5\npr\tp3\tr\t#3\topen\tsoon\npr\tp4\tr\n";
    let (rows, _) = parse(text);
    assert_eq!(rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["p1"], "another kind, a state of the other kind, no id, a since that is no number, too few fields");
}

#[test]
fn extra_fields_are_ignored_and_control_characters_are_dropped() {
    let (rows, _) = parse("pr\tp\x1b[31m1\tre\x07po\t#1 \x1b]0;t\x07x\topen\t5\turl\tnote\textra\tmore\n");
    assert_eq!((rows[0].id.as_str(), rows[0].name.as_str(), rows[0].note.as_str()), ("p[31m1", "repo", "note"));
    assert!(!rows[0].ref_.contains('\x1b'));
}

#[test]
fn lines_and_none_valid_is_no_answer_nothing_printed_is_an_answer_of_none() {
    assert!(answer("<html>503</html>\nservice unavailable\n").is_none());
    assert!(answer("").is_some_and(|(r, s)| r.is_empty() && s.is_empty()));
    assert!(answer("stat\t1\tPRs\t0\t\t0\n").is_some_and(|(r, s)| r.is_empty() && s.len() == 1), "a count alone is an answer");
}
