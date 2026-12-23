//! progress.rs: what a tab's `@progress` makes of it at a time; now is 1000 where a test does not say.
use super::mark;
use crate::model::{tabs, FIELDS};

/// The tab as model.rs reads it, its pane running `command` and its option holding `raw`.
fn show(raw: &str, command: &str, now: i64) -> Option<(char, Option<u8>, &'static str)> {
    let mut f = vec![""; FIELDS.len()];
    for (i, v) in [(1, "1"), (2, "x"), (6, "1"), (15, "%1"), (17, command), (27, raw)] {
        f[i] = v;
    }
    let tab = tabs(&[f.join("\t")]).remove(0);
    mark(&tab, now).map(|m| (m.glyph, m.percent, m.kind))
}

#[test]
fn each_state_has_its_glyph_percent_and_colour() {
    assert_eq!(show("1;42;1000", "make", 1000), Some(('▄', Some(42), "busy")));
    assert_eq!(show("2;42;1000", "make", 1000), Some(('✗', Some(42), "fail")), "an error keeps the last percent");
    assert_eq!(show("2;0;1000", "make", 1000), Some(('✗', None, "fail")), "or none, where none was ever known");
    assert_eq!(show("3;42;1000", "make", 1000), Some(('◌', None, "busy")), "indeterminate has none to show");
    assert_eq!(show("4;42;1000", "make", 1000), Some(('⏸', Some(42), "dim")));
}

#[test]
fn the_bar_has_eight_steps_from_the_percent() {
    let glyph = |p: u8| show(&format!("1;{p};1000"), "make", 1000).unwrap().0;
    assert_eq!([0, 12, 13, 25, 37, 38, 50, 62, 63, 74, 75, 87, 88, 99, 100].map(glyph).iter().collect::<String>(), "▁▁▂▃▃▄▅▅▆▆▇▇███");
    let all: std::collections::BTreeSet<char> = (0..=100).map(glyph).collect();
    assert_eq!(all.len(), 8, "every step is used");
}

#[test]
fn a_value_that_is_not_state_percent_epoch_is_no_progress() {
    for raw in ["", "1;42", "1;42;1000;7", "0;0;1000", "5;42;1000", "1;101;1000", "1;-1;1000", "+1;42;1000", "1; 42;1000", "1;42;x", "1;;1000", ";;", "1;42;-5",
                "1;4.2;1000", "10;42;1000", "1;42;99999999999999999999"] {
        assert_eq!(show(raw, "make", 1000), None, "{raw:?}");
    }
    assert!(show("1;0;1000", "make", 1000).is_some() && show("1;100;1000", "make", 1000).is_some());
}

#[test]
fn a_shell_in_the_foreground_ends_it_after_3_seconds_an_error_after_10() {
    for shell in ["sh", "bash", "zsh", "fish", "dash"] {
        assert!(show("1;42;997", shell, 1000).is_some(), "{shell}: 3 s old is not older than 3");
        assert_eq!(show("1;42;996", shell, 1000), None, "{shell}");
        assert!(show("2;42;990", shell, 1000).is_some(), "{shell}: an error stays for 10");
        assert_eq!(show("2;42;989", shell, 1000), None, "{shell}");
    }
    for other in ["make", "claude", "sleep", "tabrail-progress", "bashful", ""] {
        assert!(show("1;42;996", other, 1000).is_some(), "{other:?} is no shell: it runs");
    }
}

#[test]
fn nothing_reported_for_5_minutes_ends_it_whatever_runs() {
    assert!(show("1;42;700", "make", 1000).is_some(), "300 s old is not older than 5 minutes");
    for command in ["make", "claude", "zsh"] {
        assert_eq!(show("1;42;699", command, 1000), None, "{command}");
        assert_eq!(show("3;42;0", command, 1000), None, "{command}");
    }
}

#[test]
fn a_report_stamped_ahead_is_new_up_to_a_minute() {
    assert!(show("1;42;1060", "zsh", 1000).is_some(), "a clock that moved back: not older than anything");
    for command in ["zsh", "make"] {
        assert_eq!(show("1;42;1061", command, 1000), None, "{command}: further ahead (milliseconds, a clock far off) it would never end");
        assert_eq!(show("1;50;1797732127000", command, 1000), None, "{command}");
    }
}
