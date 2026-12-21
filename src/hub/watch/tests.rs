use super::super::pane::EVERY;
use super::*;

const EPOCH: u64 = 1_700_000_000;
const CLAUDE_IF: &str = "if -F -t '%7' '#{!=:#{pane_current_command},claude}' ";

/// The data of a `%output` line, as tmux escapes it.
fn esc(raw: &[u8]) -> Vec<u8> {
    raw.iter().flat_map(|&b| if b < 32 || b == b'\\' { format!("\\{b:03o}").into_bytes() } else { vec![b] }).collect()
}

pub(super) fn cmds(acts: Vec<Act>) -> Vec<String> {
    acts.into_iter().filter_map(|a| if let Act::Cmd(c) = a { Some(c) } else { None }).collect()
}

fn feed(w: &mut Watch, pane: &str, raw: &[u8], at: Instant) -> Vec<Act> {
    w.line(pane.as_bytes(), &esc(raw), at, EPOCH)
}

fn set(percent_state: &str, epoch: u64) -> String {
    format!("{CLAUDE_IF}\"set -p -t '%7' @progress '{percent_state};{epoch}'\"")
}

fn ms(t0: Instant, n: u64) -> Instant {
    t0 + Duration::from_millis(n)
}

#[test]
fn a_report_sets_the_option_but_in_a_claude_pane_tmux_leaves_it_alone() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    assert_eq!(cmds(feed(&mut w, "%7", b"\x1b]9;4;1;57\x07", t0)), [set("1;57", EPOCH)]);
}

#[test]
fn zero_clears_and_the_same_clear_again_is_not_sent_but_the_first_always_is() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let clear = format!("{CLAUDE_IF}\"set -pu -t '%7' @progress\"");
    assert_eq!(cmds(feed(&mut w, "%7", b"\x1b]9;4;0\x07", t0)), [clear.clone()], "the hub cannot know that nothing is set before it has set or unset");
    assert!(cmds(feed(&mut w, "%7", b"\x1b]9;4;0\x07", ms(t0, 1000))).is_empty());
    feed(&mut w, "%7", b"\x1b]9;4;1;5\x07", ms(t0, 2000));
    assert_eq!(cmds(feed(&mut w, "%7", b"\x1b]9;4;0\x07", ms(t0, 3000))), [clear]);
}

#[test]
fn an_unchanged_report_waits_a_minute_and_then_carries_a_new_stamp() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let at = |s| t0 + Duration::from_secs(s);
    assert_eq!(cmds(w.line(b"%7", &esc(b"\x1b]9;4;1;5\x07"), at(0), EPOCH)).len(), 1);
    assert!(cmds(w.line(b"%7", &esc(b"\x1b]9;4;1;5\x07"), at(10), EPOCH + 10)).is_empty());
    assert_eq!(cmds(w.line(b"%7", &esc(b"\x1b]9;4;1;6\x07"), at(11), EPOCH + 11)), [set("1;6", EPOCH + 11)]);
    assert!(cmds(w.line(b"%7", &esc(b"\x1b]9;4;1;6\x07"), at(70), EPOCH + 70)).is_empty(), "59 seconds: still the same");
    assert_eq!(cmds(w.line(b"%7", &esc(b"\x1b]9;4;1;6\x07"), at(71), EPOCH + 71)), [set("1;6", EPOCH + 71)], "a minute: set again, its stamp new");
}

#[test]
fn a_report_without_a_percent_keeps_the_last_one_even_one_that_was_held_and_a_clear_forgets_it() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    feed(&mut w, "%7", b"\x1b]9;4;1;40\x07", t0);
    assert!(cmds(feed(&mut w, "%7", b"\x1b]9;4;4\x07", ms(t0, 1000))).iter().all(|c| c.contains("'4;40;")));
    feed(&mut w, "%7", b"\x1b]9;4;1;70\x07", ms(t0, 1100)); // held
    feed(&mut w, "%7", b"\x1b]9;4;3\x07", ms(t0, 1200)); // replaces it, and the 70 it reported is what it keeps
    assert_eq!(cmds(w.wait(Wait::Set("%7".into()), ms(t0, 1700), EPOCH)), [set("3;70", EPOCH)]);
    feed(&mut w, "%7", b"\x1b]9;4;0\x07", ms(t0, 3000));
    assert_eq!(cmds(feed(&mut w, "%7", b"\x1b]9;4;2\x07", ms(t0, 4000))), [set("2;0", EPOCH)], "the next job starts from nothing");
}

#[test]
fn panes_are_kept_apart_and_a_bad_id_is_ignored() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let half = esc(b"\x1b]9;4;1;");
    assert!(w.line(b"%1", &half, t0, EPOCH).is_empty() && w.line(b"%2", &esc(b"57\x07"), t0, EPOCH).is_empty());
    assert_eq!(cmds(w.line(b"%1", &esc(b"57\x07"), t0, EPOCH)).len(), 1);
    for bad in ["%", "7", "%7x", "%7;kill-server", "%'", "%12345678901", ""] {
        assert!(feed(&mut w, bad, b"\x1b]9;4;1;5\x07", t0).is_empty(), "{bad}");
    }
}

mod backoff;
mod holds;
