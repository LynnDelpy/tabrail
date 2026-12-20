use super::*;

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
