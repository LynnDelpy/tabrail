//! idle.rs: the limit alone, with no claude and nothing to wait for. The fields are set here rather
//! than through TABRAIL_CHAT_IDLE, since every test shares the one process's environment.
use super::Idle;
use std::time::{Duration, Instant};

/// An Idle whose limit is `limit` ms (None: never) and whose last activity was `ago` ms back.
fn idle(limit: Option<u64>, ago: u64) -> Idle {
    let ago = Duration::from_millis(ago);
    Idle { limit: limit.map(Duration::from_millis), stopped: false,
           last: Instant::now().checked_sub(ago).unwrap_or_else(Instant::now) }
}

#[test]
fn the_limit_passes_with_nothing_running() {
    let mut i = idle(Some(10), 20);
    assert!(i.over(false), "the limit has passed");
    assert!(!i.over(false), "and claude is let go once, not again on every turn of the loop");
}

#[test]
fn a_turn_is_never_cut_and_the_limit_counts_from_its_end() {
    let mut i = idle(Some(10), 20);
    assert!(!i.over(true), "a turn is running: never cut, however long it takes");
    assert!(!i.over(false), "and the limit counts from its end, not from before it");
}

#[test]
fn zero_never_lets_it_go() {
    assert!(!idle(None, 50).over(false));
}

#[test]
fn a_key_owes_a_start_only_after_it_was_let_go() {
    assert!(!idle(Some(10), 20).woke(), "nothing has been let go yet");
    let mut i = idle(Some(10), 20);
    assert!(i.over(false) && i.woke(), "let go: the next key starts it again");
    i.started();
    assert!(!i.woke(), "and once it runs again, no key owes it a start");
}

#[test]
fn a_key_puts_the_limit_off() {
    let mut i = idle(Some(10), 20);
    i.woke();
    assert!(!i.over(false), "the limit counts from the key, not from before it");
}
