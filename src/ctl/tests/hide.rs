//! ctl.rs and ctl/ask.rs: the Esc of a question, a move, and a page hidden while a command runs. Real `sh`.
use super::{finish, req};
use crate::ctl::Ctl;
use crate::input::keys::Key;

const ESC: Key = Key::Char('\u{1b}');

fn esc(ctl: &Ctl, big: bool, keys: &[Key]) -> Vec<Key> {
    let mut keys = keys.to_vec();
    ctl.esc(&mut keys, big);
    keys
}

#[test]
fn esc_is_the_pages_only_on_a_grown_page_with_no_question_open_or_in_reach() {
    let mut c = Ctl::default();
    assert_eq!(esc(&c, true, &[Key::Down, Key::Esc]), [Key::Down, Key::Esc], "grown, no question: the page's");
    assert_eq!(esc(&c, false, &[Key::Down, Key::Esc]), [Key::Down, ESC], "not grown: a key like another");
    assert_eq!(esc(&c, true, &[Key::Esc, Key::Char('d')]), [Key::Esc, Key::Char('d')], "before the d: the page's");
    assert_eq!(esc(&c, true, &[Key::Char('d'), Key::Esc]), [Key::Char('d'), ESC], "behind a d: it may answer its question");
    c.ask("stop tun-a? y/n".into(), req("echo ran"));
    assert_eq!(esc(&c, true, &[Key::Esc]), [ESC], "a question open: its");
}

#[test]
fn the_keys_of_a_batch_answer_in_their_order_and_the_esc_cancels_in_its_place() {
    let mut c = Ctl::default();
    c.ask("stop tun-a? y/n".into(), req("echo ran"));
    assert!(c.take(Key::Char('y')) && c.running(), "y first: it runs");
    let mut c = Ctl::default();
    c.ask("stop tun-a? y/n".into(), req("echo ran"));
    assert!(c.take(ESC) && !c.take(Key::Char('y')) && !c.running(), "the Esc first: y is no answer any more");
}

#[test]
fn a_move_takes_the_question_and_the_message_off() {
    let mut c = Ctl::default();
    c.ask("stop tun-a? y/n".into(), req("echo ran"));
    c.clear();
    c.say("tun-a: already up");
    assert!(c.line().is_some());
    c.clear();
    assert!(c.line().is_none());
}

#[test]
fn a_command_hidden_meanwhile_ends_unkilled_still_counts_as_one_and_says_nothing() {
    let file = std::env::temp_dir().join(format!("tabrail-ctl-hide-{}", std::process::id()));
    let mut c = Ctl::default();
    c.ask("stop tun-a? y/n".into(), req("echo ran"));
    c.say("an old message");
    c.run(req(&format!("sleep 1; echo ok > {}", file.display())));
    c.hide();
    assert_eq!(c.line().as_deref(), Some("starting tun-a…"), "no question, no message; it still runs");
    c.run(req("echo second"));
    assert_eq!(c.line().as_deref(), Some("busy: tun-a"), "and a second one is busy, hidden and shown again");
    assert_eq!(finish(&mut c), "", "its end is not said");
    assert!(c.ended && file.exists(), "the panel is told to read anew, and it ended without being killed");
    c.run(req("echo second"));
    assert_eq!(finish(&mut c), "second", "shown again, a command and its message are as ever");
    let _ = std::fs::remove_file(&file);
}
