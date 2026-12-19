//! ctl.rs and ctl/ask.rs: what the last row says, one command at a time, the question and which keys answer it. Real `sh`.
use super::{word, Ctl, Req};
use crate::input::keys::Key;
use std::time::{Duration, Instant};

mod hide;

fn req(script: &str) -> Req {
    Req { name: "tun-a".into(), text: "starting tun-a…".into(),
          argv: ["sh", "-c", script].map(String::from).to_vec(), limit: Duration::from_secs(5) }
}

fn finish(c: &mut Ctl) -> String {
    let until = Instant::now() + Duration::from_secs(10);
    while c.run.is_some() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
        c.tick();
    }
    c.line().unwrap_or_default()
}

#[test]
fn a_word_is_safe_as_an_argument() {
    assert!(word("tun-a") && word("jump") && word("a.b_c"));
    assert!(!word("") && !word("-o") && !word("a b") && !word("a\nb") && !word("a\x1b[0m"));
}

#[test]
fn a_command_says_what_it_runs_then_its_last_line_and_a_key_takes_that_off() {
    let mut c = Ctl::default();
    c.run(req("sleep 1; echo up"));
    assert_eq!(c.line().as_deref(), Some("starting tun-a…"));
    assert_eq!(finish(&mut c), "up");
    assert!(!c.take(Key::Char('u')) && c.line().is_none(), "any key takes the message off, and is the panel's");
}

#[test]
fn a_second_command_is_busy_and_starts_nothing() {
    let (mut c, log) = (Ctl::default(), std::env::temp_dir().join(format!("tabrail-ctl-busy-{}", std::process::id())));
    c.run(req(&format!("echo x >> {}; sleep 1", log.display())));
    c.run(req(&format!("echo y >> {}", log.display())));
    assert_eq!(c.line().as_deref(), Some("busy: tun-a"));
    finish(&mut c);
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "x\n");
    let _ = std::fs::remove_file(&log);
}

#[test]
fn y_answers_and_every_other_key_cancels_and_is_used_for_nothing_else() {
    for other in [Key::Char('n'), Key::Char('x'), Key::Down, Key::Up, Key::Enter, Key::Esc, Key::Left, Key::ArrowDown] {
        let mut c = Ctl::default();
        c.ask("stop tun-a? y/n".into(), req("echo ran"));
        assert_eq!(c.line().as_deref(), Some("stop tun-a? y/n"));
        assert!(c.take(other) && c.line().is_none() && c.run.is_none(), "{other:?} cancels");
    }
    let mut c = Ctl::default();
    c.ask("stop tun-a? y/n".into(), req("echo ran"));
    assert!(c.take(Key::Char('y')));
    assert_eq!(finish(&mut c), "ran");
}

#[test]
fn the_keyboard_coming_and_going_is_no_answer_and_leaving_cancels() {
    let mut c = Ctl::default();
    c.ask("stop tun-a? y/n".into(), req("echo ran"));
    assert!(!c.take(Key::In) && c.line().is_some(), "gaining it leaves the question");
    assert!(!c.take(Key::Out) && c.line().is_none(), "losing it cancels, and the panel still hears it");
}
