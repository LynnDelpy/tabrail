//! look/text.rs: the text of every state status.rs knows, glyph cut, a waiting chat's time from `@claude_at`. Now is 1000 throughout.
use super::text;
use crate::model::{tabs, Tab, FIELDS};

/// A one-pane tab running `command`: `@claude` STATE since SINCE (field 8), written at AT (24), `2m` took, `@claude_waits` 5.
fn tab(command: &str, state: &str, since: &str, at: &str) -> Tab {
    let mut f = vec![String::new(); FIELDS.len()];
    for (i, v) in [(0, "@1"), (1, "1"), (2, "w"), (4, "proj"), (6, "1"), (7, state), (8, since), (9, "2m"), (15, "%1"), (17, command), (19, "0"), (24, at), (25, "5")] {
        f[i] = v.to_string();
    }
    tabs(&[f.join("\t")]).remove(0)
}

fn rec(mut t: Tab, state: &str, at: i64) -> Tab {
    t.record = Some((state.into(), at));
    t
}

#[test]
fn every_state_status_knows_has_its_text_without_the_glyph() {
    for (state, since, at, want, kind) in [("waiting", "700", "940", "waits 1m", "wait"), ("done", "700", "900", "2m", "done"), ("failed", "700", "900", "2m", "fail"),
                                           ("idle", "700", "900", "", "dim"), ("thinking", "970", "970", "30s", "busy"), ("writing", "700", "900", "5m", "busy"),
                                           ("running", "700", "900", "5m", "busy"), ("reading", "700", "900", "5m", "busy"), ("searching", "700", "900", "5m", "busy"),
                                           ("delegating", "700", "900", "5m", "busy"), ("somethingnew", "700", "900", "5m", "busy")] {
        assert_eq!(text(&tab("claude", state, since, at), 1000), (want.to_string(), kind), "{state}");
    }
}

#[test]
fn the_records_corrections_read_as_the_row_does_without_their_glyph() {
    for (state, record, at, want) in [("done", "shell", 950, "shell 50s"), ("idle", "busy", 950, "agents 50s"), ("writing", "shell", 950, "shell 50s"),
                                      ("waiting", "busy", 950, "5m"), ("writing", "idle", 950, "")] {
        assert_eq!(text(&rec(tab("claude", state, "700", "900"), record, at), 1000).0, want, "{state} {record}");
    }
}

#[test]
fn a_waiting_chat_after_a_long_turn_reads_how_long_it_has_waited_not_how_long_it_worked() {
    // the turn began at 200 (800 s ago) and the question came at 940: `waits 1m`, never `waits 13m`
    assert_eq!(text(&tab("claude", "waiting", "200", "940"), 1000).0, "waits 1m");
    for at in ["", "junk", "0", "-5", "1001", "99999999999"] {
        assert_eq!(text(&tab("claude", "waiting", "200", at), 1000).0, "waits", "@claude_at {at:?}: no time");
    }
    assert_eq!(text(&tab("claude", "waiting", "200", "1000"), 1000).0, "waits 0s");
    assert_eq!(text(&tab("claude", "writing", "200", "940"), 1000).0, "13m", "only a waiting chat reads its @claude_at");
}

#[test]
fn a_chat_with_no_state_says_nothing_not_what_the_shell_next_to_it_does() {
    let mut f = vec![String::new(); FIELDS.len()];
    for (i, v) in [(0, "@1"), (1, "1"), (2, "w"), (4, "proj"), (6, "1"), (11, "1"), (12, "900"), (15, "%1"), (17, "claude"), (19, "0")] {
        f[i] = v.to_string();
    }
    let t = tabs(&[f.join("\t")]).remove(0);
    assert_eq!(crate::status::status(&t, 1000).0, "⏱ 1m", "the row says the timer");
    assert_eq!(text(&t, 1000), (String::new(), "dim"));
}

#[test]
fn a_control_character_of_the_took_text_is_dropped() {
    let mut f = vec![String::new(); FIELDS.len()];
    for (i, v) in [(0, "@1"), (1, "1"), (2, "w"), (4, "proj"), (6, "1"), (7, "done"), (9, "2\x1b[31mm"), (15, "%1"), (17, "claude"), (19, "0")] {
        f[i] = v.to_string();
    }
    let t = tabs(&[f.join("\t")]).remove(0);
    assert_eq!(text(&t, 1000).0, "2[31mm", "the escape goes, the rest is text");
}

#[test]
fn only_a_lone_glyph_is_cut_and_the_status_text_of_the_rows_is_as_it_was() {
    use super::bare;
    for (full, want) in [("● waits", "waits"), ("✓ 2m", "2m"), ("✗ ", ""), ("◇", ""), ("… 3m", "3m"), ("⚙ shell 1m", "shell 1m"), ("⧉ agents 4m", "agents 4m"),
                         ("waits", "waits"), ("2m", "2m"), ("", ""), ("ab 2m", "ab 2m"), ("✓✓ 2m", "✓✓ 2m"),
                         ("x 2m", "x 2m"), ("7 2m", "7 2m"), ("x", "x"), ("7", "7")] { // one letter or digit is text, no glyph
        assert_eq!(bare(full), want, "{full:?}");
    }
    let t = tab("claude", "waiting", "200", "940");
    assert_eq!(crate::status::status(&t, 1000), ("● waits".to_string(), "wait"));
}
