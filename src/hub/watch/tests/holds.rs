use super::*;

#[test]
fn reports_too_close_wait_and_only_the_last_is_set() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    feed(&mut w, "%7", b"\x1b]9;4;1;1\x07", t0);
    let a = feed(&mut w, "%7", b"\x1b]9;4;1;2\x07\x1b]9;4;1;3\x07", ms(t0, 100));
    assert_eq!(a.len(), 1, "one wait, no command");
    assert!(matches!(&a[0], Act::After(d, Wait::Set(p)) if *d == EVERY - Duration::from_millis(100) && p == "%7"));
    assert!(feed(&mut w, "%7", b"\x1b]9;4;1;4\x07", ms(t0, 200)).is_empty(), "the wait is already on its way");
    assert_eq!(cmds(w.wait(Wait::Set("%7".into()), ms(t0, 600), EPOCH)), [set("1;4", EPOCH)]);
    assert!(w.wait(Wait::Set("%7".into()), ms(t0, 2000), EPOCH).is_empty());
}

#[test]
fn a_report_that_went_out_meanwhile_does_not_strand_the_one_held_behind_it() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    feed(&mut w, "%7", b"\x1b]9;4;1;1\x07", t0);
    feed(&mut w, "%7", b"\x1b]9;4;1;2\x07", ms(t0, 100)); // held, a wait for 500
    assert_eq!(cmds(feed(&mut w, "%7", b"\x1b]9;4;1;3\x07", ms(t0, 520))), [set("1;3", EPOCH)]); // out by itself
    assert!(feed(&mut w, "%7", b"\x1b]9;4;0\x07", ms(t0, 560)).is_empty(), "held, behind a wait that is already due");
    let acts = w.wait(Wait::Set("%7".into()), ms(t0, 600), EPOCH);
    assert!(matches!(acts.as_slice(), [Act::After(d, Wait::Set(_))] if *d == Duration::from_millis(420)), "the rest of the half second");
    let last = w.wait(Wait::Set("%7".into()), ms(t0, 1020), EPOCH);
    assert_eq!(cmds(last), [format!("{CLAUDE_IF}\"set -pu -t '%7' @progress\"")], "the clear was not lost");
}

#[test]
fn a_report_equal_to_the_one_set_drops_the_one_held() {
    let (mut w, t0) = (Watch::default(), Instant::now());
    feed(&mut w, "%7", b"\x1b]9;4;1;5\x07", t0);
    feed(&mut w, "%7", b"\x1b]9;4;1;6\x07", ms(t0, 100));
    feed(&mut w, "%7", b"\x1b]9;4;1;5\x07", ms(t0, 200)); // back to what the option holds
    assert!(w.wait(Wait::Set("%7".into()), ms(t0, 700), EPOCH).is_empty());
}
