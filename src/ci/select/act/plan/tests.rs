//! ci/select/act/plan.rs: `r` and `c` on every state, the lines that say why nothing runs, the name cut to the panel.
use super::plan;
use crate::ci::{parse::parse, runs::Run};
use std::time::Duration;

fn run(state: &str, url: &str) -> Run {
    parse(&format!("1\trepo-a\tPR #412\tbuild\t100\t{state}\t{url}\n")).remove(0)
}

fn cmd() -> Vec<String> {
    ["ctl", "--x"].map(String::from).to_vec()
}

#[test]
fn r_restarts_a_run_that_is_over_with_no_question_and_the_urls_as_an_argument_of_its_own() {
    for state in ["passed", "failed", "cancelled"] {
        let (req, ask) = plan(&run(state, "https://ci.example/1"), 'r', Some(&cmd()), 60).unwrap();
        assert!(ask.is_none(), "{state}: a restart asks nothing");
        assert_eq!(req.argv, ["ctl", "--x", "rerun", "https://ci.example/1"]);
        assert_eq!((req.limit, req.text.as_str(), req.name.as_str()), (Duration::from_secs(30), "restarting repo-a PR #412…", "repo-a PR #412"));
    }
}

#[test]
fn c_stops_a_run_that_runs_or_waits_after_a_question() {
    for state in ["running", "queued"] {
        let (req, ask) = plan(&run(state, "https://ci.example/1"), 'c', Some(&cmd()), 60).unwrap();
        assert_eq!(ask.as_deref(), Some("stop repo-a PR #412? y/n"), "{state}");
        assert_eq!(req.argv, ["ctl", "--x", "cancel", "https://ci.example/1"]);
        assert_eq!((req.limit, req.text.as_str()), (Duration::from_secs(15), "stopping repo-a PR #412…"));
    }
}

#[test]
fn the_wrong_state_says_why_whatever_the_option_is() {
    let why = |state, key| plan(&run(state, "https://ci.example/1"), key, None, 60).err().unwrap_or_default();
    assert_eq!(why("running", 'r'), "repo-a PR #412: still running");
    assert_eq!(why("queued", 'r'), "repo-a PR #412: still queued");
    assert_eq!(why("passed", 'c'), "repo-a PR #412: already passed");
    assert_eq!(why("failed", 'c'), "repo-a PR #412: already failed");
    assert_eq!(why("cancelled", 'c'), "repo-a PR #412: already cancelled");
}

#[test]
fn no_option_and_a_url_that_is_none_say_so_and_run_nothing() {
    assert_eq!(plan(&run("failed", "https://ci.example/1"), 'r', None, 60).err().as_deref(), Some("no @tabrail_ci_ctl (README)"));
    for url in ["", "-oProxyCommand=x", "ftp://ci.example/1", "https://ci.example/a b", "https://ci.example/a\u{a0}b"] {
        assert_eq!(plan(&run("failed", url), 'r', Some(&cmd()), 60).err().as_deref(), Some("repo-a PR #412: the run has no URL"), "{url:?}");
    }
}

#[test]
fn a_url_with_shell_characters_is_one_argument_and_the_name_is_cut_so_the_question_fits() {
    let url = "https://ci.example/x;touch$IFS?a='\"&b|c";
    assert_eq!(plan(&run("failed", url), 'r', Some(&cmd()), 60).unwrap().0.argv[3], url);
    for width in [14, 20, 30, 80] {
        let (_, ask) = plan(&run("running", "https://ci.example/1"), 'c', Some(&cmd()), width).unwrap();
        assert!(ask.unwrap().chars().count() <= width.max(14), "{width}");
    }
}

#[test]
fn the_open_runs_legend_names_c_and_r_exactly_where_plan_runs_them() {
    use crate::ci::open::{legend, Open};
    for state in ["running", "queued", "passed", "failed", "cancelled"] {
        for url in ["https://ci.example/1", "", "ftp://ci.example/1"] {
            for c in [Some(cmd()), None] {
                let (r, shown) = (run(state, url), legend(&Open::new(run(state, url), c.clone()), 80).unwrap());
                for (key, word) in [('c', "c stop"), ('r', "r restart")] {
                    assert_eq!(plan(&r, key, c.as_ref(), 60).is_ok(), shown.contains(word), "{state} {url:?} command {} key {key}", c.is_some());
                }
            }
        }
    }
}

