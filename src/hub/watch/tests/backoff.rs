use super::*;

/// A flood of `pane` from second `from` on (three lines a second apart trip the guard): which time it was switched off.
fn trip(w: &mut Watch, pane: &str, t0: Instant, from: u64) -> u64 {
    let big = vec![b'y'; 2 << 20];
    let acts = (from..from + 3).map(|s| w.line(pane.as_bytes(), &big, t0 + Duration::from_secs(s), EPOCH)).last().unwrap_or_default();
    let Some(Act::After(_, Wait::Check(_, time, _))) = acts.into_iter().nth(1) else { panic!("the third second trips it") };
    time
}

/// The checks of one off time that ask `if`, until the one that switches it on whatever it does (at second `from` + that number).
fn fallback(w: &mut Watch, pane: &str, time: u64, t0: Instant, from: u64) -> u64 {
    (1..3000)
        .find(|&n| matches!(w.wait(Wait::Check(pane.into(), time, n as u32), t0 + Duration::from_secs(from + n), EPOCH).as_slice(), [Act::Cmd(c)] if c.starts_with("refresh-client")))
        .map_or(0, |n| n - 1)
}

#[test]
fn a_flood_that_is_back_right_after_the_fallback_waits_twice_as_long_up_to_the_cap() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let (mut from, mut waits) = (0, vec![]);
    for _ in 0..6 {
        let time = trip(&mut w, "%3", t0, from);
        let asked = fallback(&mut w, "%3", time, t0, from + 2);
        waits.push(asked + 1);
        from += 2 + asked + 1; // on at that second, flooding at once
    }
    assert_eq!(waits, [60, 120, 240, 300, 300, 300]);
}

#[test]
fn a_pane_that_is_quiet_for_ten_seconds_after_the_fallback_starts_from_the_first_wait_again() {
    for (gap, expected) in [(7, 120), (8, 60), (500, 60)] {
        let (mut w, t0) = (Watch::default(), Instant::now());
        let time = trip(&mut w, "%3", t0, 0);
        let on = 2 + fallback(&mut w, "%3", time, t0, 2) + 1;
        let again = trip(&mut w, "%3", t0, on + gap); // trips two seconds into its flood: 9, 10 and 502 after the fallback
        assert_eq!(fallback(&mut w, "%3", again, t0, on + gap + 2) + 1, expected, "a flood {} s after the fallback", gap + 2);
    }
}

#[test]
fn every_pane_has_its_own_wait_and_the_first_of_a_pane_is_the_base() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let time = trip(&mut w, "%3", t0, 0);
    let on = 2 + fallback(&mut w, "%3", time, t0, 2) + 1;
    let (other, second) = (trip(&mut w, "%4", t0, on), trip(&mut w, "%3", t0, on));
    assert_eq!(fallback(&mut w, "%4", other, t0, on + 2) + 1, 60, "%4 has not been through a fallback");
    assert_eq!(fallback(&mut w, "%3", second, t0, on + 2) + 1, 120);
}

#[test]
fn the_first_wait_can_be_shortened_for_a_test_by_an_environment_variable() {
    for (value, first) in [(Some("6"), 6), (Some("2"), 2), (Some("60"), 60), (Some("1"), 60), (Some("61"), 60), (Some("x"), 60), (Some(""), 60), (None, 60)] {
        let (mut w, t0) = (Watch::from_env(value), Instant::now());
        let time = trip(&mut w, "%3", t0, 0);
        let on = 2 + fallback(&mut w, "%3", time, t0, 2) + 1;
        assert_eq!(on, 2 + first, "{value:?}");
        let again = trip(&mut w, "%3", t0, on);
        assert_eq!(fallback(&mut w, "%3", again, t0, on + 2) + 1, 2 * first, "{value:?}: doubled from the shortened one");
    }
}

#[test]
fn a_quiet_switch_on_between_two_floods_resets_the_wait_even_within_ten_seconds_of_the_fallback() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    let time = trip(&mut w, "%3", t0, 0);
    let on = 2 + fallback(&mut w, "%3", time, t0, 2) + 1;
    let first = trip(&mut w, "%3", t0, on); // flooding at once: the wait is 120
    // the program pauses, the quiet check switches it on (the hub does not see that), and 7.5 s after the fallback it floods again
    let big = vec![b'y'; 2 << 20];
    let at = |ms: u64| t0 + Duration::from_secs(on) + Duration::from_millis(ms);
    let acts: Vec<Act> = [5500, 6500, 7500].iter().flat_map(|&ms| w.line(b"%3", &big, at(ms), EPOCH)).collect();
    let Some(Act::After(_, Wait::Check(_, again, _))) = acts.into_iter().nth(1) else { panic!("it trips again") };
    assert_ne!(first, again);
    assert_eq!(fallback(&mut w, "%3", again, t0, on + 8) + 1, 60, "the fallback counts for the first flood after it only");
}
