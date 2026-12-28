use super::*;
use std::{cell::Cell, fs};

fn file(text: &str, tag: &str) -> File {
    let p = std::env::temp_dir().join(format!("tabrail-notify-{tag}-{}", std::process::id()));
    fs::write(&p, text).unwrap();
    let f = File::load(Some(p.clone()));
    let _ = fs::remove_file(&p);
    f
}

fn seen(name: &str) -> Seen {
    Seen { window: "@3".into(), view: false, claude: "waiting".into(), wait: false, quiet: false, finished: false, name: name.into() }
}
fn note(kind: Kind) -> Change {
    Change { note: Some(kind), ..Change::default() }
}

#[test]
fn the_delivery_is_the_files_word_and_off_for_anything_else() {
    for (text, want) in [("notify message\n", Delivery::Message), ("notify bell\n", Delivery::Bell), ("notify desktop\n", Delivery::Desktop), ("notify off\n", Delivery::Off), ("", Delivery::Off),
                         ("notify loud\n", Delivery::Off), ("notify bell\nnotify desktop\n", Delivery::Desktop), ("notifyx bell\n", Delivery::Off), ("notify Bell\n", Delivery::Off)] {
        assert_eq!(delivery(&file(text, "d")), want, "{text:?}");
    }
    assert_eq!(NAMES.map(|n| delivery(&file(&format!("notify {n}\n"), "n"))), [Delivery::Off, Delivery::Message, Delivery::Bell, Delivery::Desktop]);
}

#[test]
fn each_delivery_makes_its_own_thing_for_a_note() {
    let s = seen("proj");
    let msg = plan(&s, &note(Kind::Needs), || Delivery::Message);
    assert_eq!((msg.cmds.len(), msg.desktop.as_deref()), (1, None));
    let m = &msg.cmds[0];
    assert!(m.starts_with("run -C '#{L:#{?#{!:#{client_control_mode}},display-message -c \"#{client_name}\" -t @3 -d 5000 ") && m.ends_with("#{l:#{=30:window_name}}: needs you\" ;,}}'"), "{m}");
    let done = plan(&s, &note(Kind::Done), || Delivery::Message);
    assert!(done.cmds[0].contains("}}: done\" ;"), "{:?}", done.cmds);
    let bell = plan(&s, &note(Kind::Needs), || Delivery::Bell);
    assert_eq!((bell.cmds, bell.desktop), (vec!["run -b -t @3 \"printf '\\\\a' 2>/dev/null > #{pane_tty}\"".to_string()], None));
    let desk = plan(&s, &note(Kind::Done), || Delivery::Desktop);
    assert_eq!((desk.cmds.len(), desk.desktop.as_deref()), (0, Some("proj: done")));
    assert_eq!(plan(&s, &note(Kind::Needs), || Delivery::Off), Plan::default());
}

#[test]
fn the_delivery_is_asked_only_for_a_note_and_the_mark_goes_out_whatever_it_says() {
    let asked = Cell::new(0);
    let how = |d| { asked.set(asked.get() + 1); d };
    let both = Change { note: None, mark: true, clear: true };
    let p = plan(&seen("p"), &both, || how(Delivery::Off));
    assert_eq!(asked.get(), 0, "no note, no read of the file");
    assert_eq!(p.cmds.len(), 2);
    let (mark, clear) = (&p.cmds[0], &p.cmds[1]);
    assert!(mark.starts_with("if -F -t @3 '#{&&:#{!:#{&&:#{window_active},") && mark.contains("#{==:#{client_session},#{session_name}}") && mark.ends_with("}},#{==:#{@claude},done}}' \"set -w -t @3 @finished 1 ; set-buffer -b sidebar-refresh x\""), "{mark}");
    assert!(clear.starts_with("if -F -t @3 '#{&&:#{&&:#{window_active},") && clear.ends_with("},#{@claude}}' \"set -wu -t @3 @finished ; set-buffer -b sidebar-refresh x\""), "{clear}");
    plan(&seen("p"), &note(Kind::Needs), || how(Delivery::Off));
    assert_eq!(asked.get(), 1);
}

#[test]
fn no_name_enters_a_command_and_every_command_is_balanced() {
    let name = "a\";touch f;#(x)#{session_name}'\\%Y\n";
    let all = Change { note: Some(Kind::Needs), mark: true, clear: true };
    for how in [Delivery::Message, Delivery::Bell] {
        for c in plan(&seen(name), &all, || how).cmds {
            assert!(!c.contains("touch") && !c.contains("a\";"), "{c}");
            assert_eq!(c.matches('{').count(), c.matches('}').count(), "{c}");
        }
    }
}

#[test]
fn a_name_for_the_desktop_has_no_control_character_and_no_markup_and_is_cut_at_30() {
    assert_eq!(clean("a\tb\nc\x1b[0md"), "abc[0md");
    assert_eq!(clean("<b>x</b> & y"), " b x /b    y");
    assert_eq!(clean(&"ü".repeat(40)), "ü".repeat(30));
    assert_eq!(clean("名前"), "名前");
    assert_eq!(plan(&seen("<b>"), &note(Kind::Needs), || Delivery::Desktop).desktop.as_deref(), Some(" b : needs you"));
}
