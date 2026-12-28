//! menu/chat/origins.rs: when a path is looked up, what a frame reads meanwhile, when the loop is woken (a closure that forks nothing is the lookup).
mod more;
use super::{Origins, NOTE};
use crate::control::Event;
use std::{sync::{atomic::{AtomicUsize, Ordering::SeqCst}, mpsc::{channel, Receiver}, Arc, Mutex}, thread, time::Duration};

type Rig = (Origins, Receiver<Event>, Arc<AtomicUsize>, Arc<Mutex<Result<Option<String>, ()>>>);

/// An `Origins` answering `answer` (the test changes it) with `keep` as the time an answer stands, the loop's channel, and the count of lookups made.
fn rig(keep: Duration) -> Rig {
    let (tx, rx) = channel();
    let (calls, answer) = (Arc::new(AtomicUsize::new(0)), Arc::new(Mutex::new(Ok(Some("u1".to_string())))));
    let (c, a) = (calls.clone(), answer.clone());
    let look = Arc::new(move |p: &str| { c.fetch_add(1, SeqCst); a.lock().unwrap().clone().map(|u| u.map(|u| format!("{u}:{p}"))) });
    (Origins::with(tx, keep, look), rx, calls, answer)
}

/// Frames until the lookups out are back (`take` is what a frame does first).
fn settled(o: &mut Origins) {
    for _ in 0..5000 {
        o.take();
        if o.asked.is_empty() { return }
        thread::sleep(Duration::from_millis(1));
    }
    panic!("a lookup did not come back");
}

fn noted(rx: &Receiver<Event>) -> bool { matches!(rx.recv_timeout(Duration::from_secs(5)), Ok(Event::Note(n)) if n == NOTE) }
const HOUR: Duration = Duration::from_secs(3600);
/// No note comes: one is sent the moment after the answers, which 50 ms is long past.
fn quiet(rx: &Receiver<Event>) -> bool { rx.recv_timeout(Duration::from_millis(50)).is_err() }

#[test]
fn a_path_is_unknown_until_its_answer_comes_and_the_loop_is_woken_once_for_it() {
    let (mut o, rx, calls, _) = rig(HOUR);
    assert_eq!(o.get("/a"), None, "no answer yet: the frame does not wait for one");
    o.start();
    assert!(noted(&rx), "the first answer wakes the loop");
    o.take();
    assert_eq!(o.get("/a"), Some(Some("u1:/a".into())));
    assert_eq!((calls.load(SeqCst), quiet(&rx)), (1, true), "one lookup, one note");
}

#[test]
fn an_answer_under_a_minute_old_is_not_asked_for_again_and_wakes_nothing() {
    let (mut o, rx, calls, _) = rig(HOUR);
    o.get("/a"); o.start(); assert!(noted(&rx)); o.take();
    for _ in 0..3 { assert_eq!(o.get("/a"), Some(Some("u1:/a".into()))); o.start(); }
    settled(&mut o);
    assert_eq!((calls.load(SeqCst), quiet(&rx)), (1, true));
}

#[test]
fn a_path_with_no_origin_is_an_answer_asked_for_once_and_an_empty_path_is_no_lookup() {
    let (mut o, rx, calls, answer) = rig(HOUR);
    *answer.lock().unwrap() = Ok(None);
    assert_eq!((o.get("/none"), o.get("")), (None, Some(None)), "tmux could not read the directory: none at once");
    o.start(); assert!(noted(&rx)); o.take();
    for _ in 0..3 { assert_eq!(o.get("/none"), Some(None), "none is an answer"); o.start(); }
    settled(&mut o);
    assert_eq!((calls.load(SeqCst), quiet(&rx)), (1, true), "never asked again inside the minute, and the empty path never");
}

#[test]
fn a_stale_answer_stays_while_it_is_asked_again_and_a_path_in_flight_is_not_queued_twice() {
    let (mut o, rx, calls, answer) = rig(Duration::ZERO);
    o.get("/a"); o.start(); assert!(noted(&rx)); o.take();
    let held = answer.lock().unwrap(); // the next lookup waits for the test
    for _ in 0..4 { assert_eq!(o.get("/a"), Some(Some("u1:/a".into())), "stale, and still what the frame reads"); o.start(); }
    drop(held);
    settled(&mut o);
    assert_eq!((calls.load(SeqCst), quiet(&rx)), (2, true), "one more lookup, not four, and the same answer: no note");
}

#[test]
fn a_changed_answer_wakes_the_loop_once_and_replaces_the_old_one() {
    let (mut o, rx, _, answer) = rig(Duration::ZERO);
    o.get("/a"); o.start(); assert!(noted(&rx)); o.take();
    *answer.lock().unwrap() = Ok(Some("u2".into()));
    o.get("/a"); o.start();
    assert!(noted(&rx), "another URL: a frame must write the menu again");
    o.take();
    assert_eq!(o.get("/a"), Some(Some("u2:/a".into())));
    *answer.lock().unwrap() = Ok(None);
    o.get("/a"); o.start(); assert!(noted(&rx), "an origin that is gone is a change too");
}

#[test]
fn paths_due_in_one_frame_are_one_batch_and_one_note() {
    let (mut o, rx, calls, _) = rig(HOUR);
    for p in ["/a", "/b", "/c", "/a"] { assert_eq!(o.get(p), None); }
    o.start(); assert!(noted(&rx)); settled(&mut o);
    assert_eq!((calls.load(SeqCst), quiet(&rx)), (3, true), "a path twice in a frame is asked once, and one note for the three");
    assert_eq!(["/a", "/b", "/c"].map(|p| o.get(p).is_some()), [true; 3]);
}
