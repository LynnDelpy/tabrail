use super::*;
use std::time::Duration;

fn secs(f: &mut Flood, t0: Instant, from: u64, to: u64, bytes: usize) -> Vec<bool> {
    (from..to).map(|s| f.add(bytes, t0 + Duration::from_secs(s))).collect()
}

#[test]
fn two_hot_seconds_in_a_row_are_a_flood() {
    let t0 = Instant::now();
    let mut f = Flood::new(t0);
    assert_eq!(secs(&mut f, t0, 1, 6, 2 << 20), [false, true, false, true, false]);
}

#[test]
fn a_quiet_second_in_between_starts_the_count_over() {
    let t0 = Instant::now();
    let mut f = Flood::new(t0);
    assert_eq!(secs(&mut f, t0, 1, 2, 2 << 20), [false]);
    assert_eq!(secs(&mut f, t0, 2, 3, 1000), [false]);
    assert_eq!(secs(&mut f, t0, 3, 5, 2 << 20), [false, true]);
}

#[test]
fn a_slow_trickle_and_a_long_silence_are_never_hot() {
    let t0 = Instant::now();
    let mut f = Flood::new(t0);
    assert!(secs(&mut f, t0, 1, 60, 4000).iter().all(|&h| !h));
    assert!(!f.add(1 << 20, t0 + Duration::from_secs(600)), "a megabyte after ten minutes is no flood");
}
