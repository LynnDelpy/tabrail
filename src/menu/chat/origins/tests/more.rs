//! menu/chat/origins.rs: what is kept, how old, and for how long (the rest of tests.rs).
use super::{noted, quiet, rig, settled};
use std::sync::atomic::Ordering::SeqCst;
use std::{thread, time::Duration};

#[test]
fn an_entry_no_frame_asks_about_goes_once_it_is_stale_and_one_in_use_stays() {
    let (mut o, rx, _, _) = rig(Duration::from_millis(30));
    o.get("/a"); o.get("/b"); o.start(); assert!(noted(&rx)); o.take(); thread::sleep(Duration::from_millis(60));
    o.get("/a"); o.start(); // /b was not asked for in this frame; /a, stale, is asked again
    assert!(o.seen.contains_key("/a") && !o.seen.contains_key("/b"), "{:?}", o.seen.keys().collect::<Vec<_>>());
}

#[test]
fn a_git_that_gave_no_answer_leaves_what_was_kept_and_wakes_nothing() {
    let (mut o, rx, _, answer) = rig(Duration::ZERO);
    o.get("/a"); o.start(); assert!(noted(&rx)); o.take();
    *answer.lock().unwrap() = Ok(Some("u2".into())); o.get("/a"); o.start(); assert!(noted(&rx)); o.take();
    *answer.lock().unwrap() = Err(());
    o.get("/a"); o.start(); settled(&mut o);
    assert_eq!((o.get("/a"), quiet(&rx)), (Some(Some("u2:/a".into())), true), "a timeout is no origin that is gone");
}

#[test]
fn a_first_lookup_that_gave_no_answer_is_unknown_never_none_and_is_not_asked_again_for_a_minute() {
    let (mut o, rx, calls, answer) = rig(Duration::from_secs(3600));
    *answer.lock().unwrap() = Err(());
    for _ in 0..4 { assert_eq!(o.get("/a"), None, "plain default: a timeout is no answer, and none is one"); o.start(); settled(&mut o); }
    assert_eq!((calls.load(SeqCst), quiet(&rx)), (1, true), "one lookup, and no note: nothing is new");
}

#[test]
fn an_answer_is_as_old_as_its_lookup_not_as_the_frame_that_took_it() {
    let (mut o, rx, _, _) = rig(Duration::from_millis(40));
    o.get("/a"); o.start(); assert!(noted(&rx)); // the answer waits in the channel while the sidebar is hidden
    thread::sleep(Duration::from_millis(80)); o.take();
    assert!(o.get("/a").is_some() && o.due == ["/a"], "stale at once, so asked again: {:?}", o.due);
}
