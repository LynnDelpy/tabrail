use super::*;

/// The data of a `%output` line, as tmux escapes it.
fn esc(raw: &[u8]) -> Vec<u8> {
    raw.iter().flat_map(|&b| if b < 32 || b == b'\\' { format!("\\{b:03o}").into_bytes() } else { vec![b] }).collect()
}

fn cmds(acts: Vec<Act>) -> Vec<String> {
    acts.into_iter().filter_map(|a| if let Act::Cmd(c) = a { Some(c) } else { None }).collect()
}

fn feed(w: &mut Watch, pane: &str, raw: &[u8], at: Instant) -> Vec<Act> {
    w.line(pane.as_bytes(), &esc(raw), at)
}

#[test]
fn a_report_sets_the_option_but_not_in_a_claude_pane() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let c = cmds(feed(&mut w, "%7", b"\x1b]9;4;1;57\x07", t0));
    assert_eq!(c.len(), 1);
    let (head, tail) = c[0].split_once("\"set -p").expect("a set inside an if");
    assert_eq!(head, "if -F -t '%7' '#{!=:#{pane_current_command},claude}' ");
    assert!(tail.starts_with(" -t '%7' @progress '1;57;") && tail.ends_with("'\""), "{tail}");
}

#[test]
fn zero_clears_and_a_clear_of_nothing_is_not_sent() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    assert!(cmds(feed(&mut w, "%7", b"\x1b]9;4;0\x07", t0)).is_empty());
    feed(&mut w, "%7", b"\x1b]9;4;1;5\x07", t0);
    assert_eq!(cmds(feed(&mut w, "%7", b"\x1b]9;4;0\x07", t0 + Duration::from_secs(1))), ["set -pu -t '%7' @progress"]);
}

#[test]
fn an_unchanged_report_waits_a_minute_and_a_change_does_not() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let at = |s| t0 + Duration::from_secs(s);
    assert_eq!(cmds(feed(&mut w, "%7", b"\x1b]9;4;1;5\x07", at(0))).len(), 1);
    assert!(cmds(feed(&mut w, "%7", b"\x1b]9;4;1;5\x07", at(10))).is_empty());
    assert_eq!(cmds(feed(&mut w, "%7", b"\x1b]9;4;1;6\x07", at(11))).len(), 1);
    assert!(cmds(feed(&mut w, "%7", b"\x1b]9;4;1;6\x07", at(72))).len() == 1, "after a minute it is set again, its stamp new");
}

#[test]
fn a_report_without_a_percent_keeps_the_last_one() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    feed(&mut w, "%7", b"\x1b]9;4;1;40\x07", t0);
    let c = cmds(feed(&mut w, "%7", b"\x1b]9;4;4\x07", t0 + Duration::from_secs(1)));
    assert!(c[0].contains("@progress '4;40;"), "{c:?}");
}

#[test]
fn reports_too_close_wait_and_only_the_last_is_set() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    feed(&mut w, "%7", b"\x1b]9;4;1;1\x07", t0);
    let a = feed(&mut w, "%7", b"\x1b]9;4;1;2\x07\x1b]9;4;1;3\x07", t0 + Duration::from_millis(100));
    assert_eq!(a.len(), 1, "one wait, no command");
    assert!(matches!(&a[0], Act::After(d, Wait::Set(p)) if *d == EVERY && p == "%7"));
    assert!(feed(&mut w, "%7", b"\x1b]9;4;1;4\x07", t0 + Duration::from_millis(200)).is_empty(), "the wait is already on its way");
    let c = cmds(w.wait(Wait::Set("%7".into()), t0 + Duration::from_millis(600)));
    assert!(c.len() == 1 && c[0].contains("@progress '1;4;"), "{c:?}");
    assert!(w.wait(Wait::Set("%7".into()), t0 + Duration::from_secs(2)).is_empty());
}

#[test]
fn a_clear_that_came_too_soon_is_not_lost() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    feed(&mut w, "%7", b"\x1b]9;4;1;99\x07", t0);
    feed(&mut w, "%7", b"\x1b]9;4;0\x07", t0 + Duration::from_millis(50));
    assert_eq!(cmds(w.wait(Wait::Set("%7".into()), t0 + Duration::from_millis(600))), ["set -pu -t '%7' @progress"]);
}

#[test]
fn panes_are_kept_apart_and_a_bad_id_is_ignored() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let half = esc(b"\x1b]9;4;1;");
    assert!(w.line(b"%1", &half, t0).is_empty() && w.line(b"%2", &esc(b"57\x07"), t0).is_empty());
    assert_eq!(cmds(w.line(b"%1", &esc(b"57\x07"), t0)).len(), 1);
    for bad in ["%", "7", "%7x", "%7;kill-server", "%'", "%12345678901", ""] {
        assert!(feed(&mut w, bad, b"\x1b]9;4;1;5\x07", t0).is_empty(), "{bad}");
    }
}

#[test]
fn a_flood_is_switched_off_and_asked_after_every_second_until_it_is_quiet() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let big = vec![b'y'; 2 << 20];
    assert!(w.line(b"%3", &big, t0).is_empty() && w.line(b"%3", &big, t0 + Duration::from_secs(1)).is_empty());
    let acts = w.line(b"%3", &big, t0 + Duration::from_secs(2));
    assert!(matches!(&acts[0], Act::Cmd(c) if c == "refresh-client -A '%3:off'"));
    let Act::After(d, Wait::Check(p, time, 1)) = &acts[1] else { panic!("a check follows") };
    assert!(*d == Duration::from_secs(1) && p == "%3");
    let next = w.wait(Wait::Check(p.clone(), *time, 1), t0 + Duration::from_secs(3));
    let Act::Cmd(c) = &next[0] else { panic!("a command first") };
    assert!(c.starts_with("if -F -t '%3' '#{e|<:#{window_activity},") && c.ends_with("}' \"refresh-client -A '%3:on'\""), "{c}");
    assert!(matches!(&next[1], Act::After(_, Wait::Check(_, _, 2))));
}

#[test]
fn the_checks_end_when_output_long_after_the_off_shows_it_is_on_and_a_new_flood_starts_its_own() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let (big, at) = (vec![b'y'; 2 << 20], |s| t0 + Duration::from_secs(s));
    w.line(b"%3", &big, at(0));
    w.line(b"%3", &big, at(1));
    let Act::After(_, Wait::Check(_, first, _)) = w.line(b"%3", &big, at(2)).remove(1) else { panic!() };
    w.line(b"%3", b"x", at(3)); // what tmux had queued still comes behind the off
    assert!(!w.wait(Wait::Check("%3".into(), first, 2), at(3)).is_empty(), "the checks go on");
    w.line(b"%3", b"x", at(6)); // output four seconds after it: it is on
    assert!(w.wait(Wait::Check("%3".into(), first, 3), at(7)).is_empty());
    w.line(b"%3", &big, at(7));
    let Act::After(_, Wait::Check(_, second, _)) = w.line(b"%3", &big, at(8)).remove(1) else { panic!() };
    assert_ne!(first, second);
    assert!(w.wait(Wait::Check("%3".into(), first, 4), at(9)).is_empty(), "the first flood's checks are over");
    assert!(!w.wait(Wait::Check("%3".into(), second, 1), at(9)).is_empty());
}

#[test]
fn after_a_minute_of_checks_it_is_switched_on_whatever_it_does() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let big = vec![b'y'; 2 << 20];
    w.line(b"%3", &big, t0);
    w.line(b"%3", &big, t0 + Duration::from_secs(1));
    let Act::After(_, Wait::Check(_, time, _)) = w.line(b"%3", &big, t0 + Duration::from_secs(2)).remove(1) else { panic!() };
    let last = w.wait(Wait::Check("%3".into(), time, GIVE_UP), t0 + Duration::from_secs(62));
    assert!(matches!(last.as_slice(), [Act::Cmd(c)] if c == "refresh-client -A '%3:on'"));
}
