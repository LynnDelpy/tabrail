use super::tests::cmds;
use super::*;

const EPOCH: u64 = 1_700_000_000;

fn flood(w: &mut Watch, pane: &[u8], t0: Instant, from: u64) -> Vec<Act> {
    let big = vec![b'y'; 2 << 20];
    (from..from + 3).map(|s| w.line(pane, &big, t0 + Duration::from_secs(s), EPOCH)).last().unwrap_or_default()
}

#[test]
fn a_flood_is_switched_off_and_asked_after_every_second_until_it_is_quiet() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let big = vec![b'y'; 2 << 20];
    assert!(w.line(b"%3", &big, t0, EPOCH).is_empty() && w.line(b"%3", &big, t0 + Duration::from_secs(1), EPOCH).is_empty());
    let acts = w.line(b"%3", &big, t0 + Duration::from_secs(2), EPOCH);
    assert!(matches!(&acts[0], Act::Cmd(c) if c == "refresh-client -A '%3:pause'"));
    let Act::After(d, Wait::Check(p, time, 1)) = &acts[1] else { panic!("a check follows") };
    assert!(*d == Duration::from_secs(1) && p == "%3");
    let next = w.wait(Wait::Check(p.clone(), *time, 1), t0 + Duration::from_secs(3), 5000);
    let Act::Cmd(c) = &next[0] else { panic!("a command first") };
    assert_eq!(c, "if -F -t '%3' '#{e|<:#{window_activity},4999}' \"refresh-client -A '%3:continue'\"", "no output for a second: before the second before now");
    assert!(matches!(&next[1], Act::After(_, Wait::Check(_, _, 2))));
}

#[test]
fn the_checks_end_when_output_long_after_the_off_shows_it_is_on_and_a_new_flood_starts_its_own() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let (big, at) = (vec![b'y'; 2 << 20], |s| t0 + Duration::from_secs(s));
    w.line(b"%3", &big, at(0), EPOCH);
    w.line(b"%3", &big, at(1), EPOCH);
    let Act::After(_, Wait::Check(_, first, _)) = w.line(b"%3", &big, at(2), EPOCH).remove(1) else { panic!() };
    w.line(b"%3", b"x", at(3), EPOCH); // what tmux had already written still comes behind the pause
    assert!(!w.wait(Wait::Check("%3".into(), first, 2), at(3), EPOCH).is_empty(), "the checks go on");
    w.line(b"%3", b"x", at(6), EPOCH); // output four seconds after it: it is on
    assert!(w.wait(Wait::Check("%3".into(), first, 3), at(7), EPOCH).is_empty());
    w.line(b"%3", &big, at(7), EPOCH);
    let Act::After(_, Wait::Check(_, second, _)) = w.line(b"%3", &big, at(8), EPOCH).remove(1) else { panic!() };
    assert_ne!(first, second);
    assert!(w.wait(Wait::Check("%3".into(), first, 4), at(9), EPOCH).is_empty(), "the first flood's checks are over");
    assert!(!w.wait(Wait::Check("%3".into(), second, 1), at(9), EPOCH).is_empty());
}

#[test]
fn the_sixtieth_check_switches_it_on_whatever_it_does_and_the_one_before_asks() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let Act::After(_, Wait::Check(_, time, _)) = flood(&mut w, b"%3", t0, 0).remove(1) else { panic!() };
    assert_eq!(BASE, 60);
    assert!(matches!(w.wait(Wait::Check("%3".into(), time, 59), t0, EPOCH).as_slice(), [Act::Cmd(c), Act::After(..)] if c.starts_with("if -F")));
    let last = w.wait(Wait::Check("%3".into(), time, 60), t0, EPOCH);
    assert!(matches!(last.as_slice(), [Act::Cmd(c)] if c == "refresh-client -A '%3:continue'"));
}

#[test]
fn a_pane_that_is_off_is_not_forgotten_when_the_table_is_cleared_of_the_closed_ones() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let Act::After(_, Wait::Check(_, time, _)) = flood(&mut w, b"%3", t0, 0).remove(1) else { panic!() };
    for n in 10..2020 {
        w.line(format!("%{n}").as_bytes(), b"x", t0, EPOCH);
    }
    assert!(!w.wait(Wait::Check("%3".into(), time, 1), t0, EPOCH).is_empty(), "still known: its checks go on");
}

#[test]
fn a_sequence_cut_by_the_gap_of_an_off_does_not_join_what_comes_after_it() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    flood(&mut w, b"%3", t0, 0);
    w.line(b"%3", b"\\033]9;4;1;5", t0 + Duration::from_secs(3), EPOCH); // the start of a report, then the rest of the output was dropped
    let acts = w.line(b"%3", b"7\\007", t0 + Duration::from_secs(8), EPOCH); // on again: the 7 and the BEL are no report
    assert!(cmds(acts).is_empty());
}

#[test]
fn a_wait_that_could_not_be_started_is_put_right() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    feed_two_reports(&mut w, t0);
    assert!(w.abandon(Wait::Set("%7".into())).is_empty());
    let again = w.line(b"%7", b"\\033]9;4;1;9\\007", t0 + Duration::from_millis(150), EPOCH);
    assert!(matches!(again.as_slice(), [Act::After(_, Wait::Set(_))]), "a new wait may be started: waiting is not stuck");
    let Act::After(_, Wait::Check(_, time, _)) = flood(&mut w, b"%3", t0, 0).remove(1) else { panic!() };
    assert!(matches!(w.abandon(Wait::Check("%3".into(), time, 5)).as_slice(), [Act::Cmd(c)] if c == "refresh-client -A '%3:continue'"));
    assert!(w.abandon(Wait::Check("%3".into(), time + 99, 5)).is_empty(), "not a pane that went off again since");
}

fn feed_two_reports(w: &mut Watch, t0: Instant) {
    w.line(b"%7", b"\\033]9;4;1;1\\007", t0, EPOCH);
    w.line(b"%7", b"\\033]9;4;1;2\\007", t0 + Duration::from_millis(50), EPOCH);
}
