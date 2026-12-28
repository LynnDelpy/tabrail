//! auto.rs: tmux's answer, COLORFGBG's ranges and the order they are asked in.
use crate::theme::auto::{colorfgbg, pick, tmux, Bg::{Dark, Light}};

#[test]
fn only_light_and_dark_are_tmuxs_answer() {
    assert_eq!([tmux("light"), tmux("dark\n"), tmux(" light "), tmux(""), tmux("Light"), tmux("unknown"), tmux("light dark")], [Some(Light), Some(Dark), Some(Light), None, None, None, None]);
}

#[test]
fn colorfgbgs_last_field_is_the_background_by_the_terminals_numbering() {
    for (v, want) in [("15;0", Some(Dark)), ("0;15", Some(Light)), ("0;7", Some(Light)), ("0;8", Some(Dark)), ("0;6", Some(Dark)), ("0;9", Some(Light)), ("7;default;0", Some(Dark)),
                      ("0;default;15", Some(Light)), ("0; 15", Some(Light)), ("0", Some(Dark)), ("15", Some(Light)), ("0;16", None), ("0;255", None), ("0;-1", None), ("0;default", None),
                      ("default;default", None), ("", None), (";", None), ("a;b", None)] {
        assert_eq!(colorfgbg(v), want, "{v:?}");
    }
}

#[test]
fn tmux_is_asked_first_then_colorfgbg_then_dark() {
    assert_eq!([pick("light", "0;0"), pick("dark", "0;15"), pick("", "0;15"), pick("junk", "0;7"), pick("", "0;0"), pick("", ""), pick("", "default;default")], [Light, Dark, Light, Light, Dark, Dark, Dark]);
}

#[test]
fn tmux_is_asked_for_the_panes_session_in_a_second_and_by_the_one_format() {
    use crate::theme::start::argv;
    assert_eq!(argv(Some("%7")), ["-k", "1", "1", "tmux", "display", "-p", "-t", "%7", "#{client_theme}"]);
    assert_eq!(argv(None), ["-k", "1", "1", "tmux", "display", "-p", "#{client_theme}"], "no pane: the server tmux finds");
}
