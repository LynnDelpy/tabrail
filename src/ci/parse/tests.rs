//! ci/parse.rs: the format, what is skipped, what an output is.
use super::{answer, parse};
use crate::ci::runs::State;

fn line(id: &str, start: i64, state: &str) -> String {
    format!("{id}\trepo-a\tmain\tplan\t{start}\t{state}\thttps://ci.example/{id}")
}

#[test]
fn a_line_has_seven_fields_and_the_stage_may_be_empty() {
    let runs = parse("7\trepo-a\tPR #4\t\t9000\trunning\thttps://ci.example/7\n");
    assert_eq!((runs[0].id.as_str(), runs[0].branch.as_str(), runs[0].stage.as_str(), runs[0].start), ("7", "PR #4", "", 9000));
    assert_eq!((runs[0].state, runs[0].url.as_str()), (State::Running, "https://ci.example/7"));
}

#[test]
fn a_line_that_is_no_run_is_skipped() {
    let text = "short\tline\n\n\tn\tb\ts\t1\trunning\tu\nx\tn\tb\ts\tsoon\trunning\tu\nx\tn\tb\ts\t1\tbroken\tu\nok\tn\tb\ts\t1\tqueued\n";
    let runs = parse(text);
    assert_eq!(runs.len(), 1);
    assert_eq!((runs[0].id.as_str(), runs[0].state, runs[0].url.as_str()), ("ok", State::Queued, ""));
}

#[test]
fn control_characters_never_reach_the_screen() {
    let runs = parse("1\tre\x1b[2Jpo\tma\x07in\ts\x1b[H\x1b[31mage\t1\trunning\thttps://x/\x1b]0;y\x07\n");
    assert_eq!((runs[0].name.as_str(), runs[0].branch.as_str(), runs[0].url.as_str()), ("re[2Jpo", "main", "https://x/]0;y"));
    assert_eq!(runs[0].stage, "s[H[31mage");
}

#[test]
fn lines_and_not_one_a_run_is_no_answer_nothing_printed_is() {
    assert!(answer("<html>502 Bad Gateway</html>\n").is_none());
    assert!(answer("").is_some_and(|r| r.is_empty()) && answer("\n  \n").is_some_and(|r| r.is_empty()));
    assert_eq!(answer(&format!("junk\n{}\n", line("a", 9000, "running"))).map(|r| r.len()), Some(1));
}
