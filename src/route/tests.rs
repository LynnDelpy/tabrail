use super::*;

fn hidden() -> View {
    View { window: "@4".into(), shown: false }
}

#[test]
fn the_shown_sidebar_takes_everything() {
    let v = View { window: "@4".into(), shown: true };
    for line in ["%window-renamed @9 x", "%paste-buffer-changed sidebar-refresh", "%session-window-changed $1 @9"] {
        assert!(wants(&v, line), "{line}");
    }
}

#[test]
fn a_hidden_one_hears_of_its_own_tab_becoming_current_and_of_no_other() {
    assert!(wants(&hidden(), "%session-window-changed $1 @4"));
    assert!(!wants(&hidden(), "%session-window-changed $1 @5"));
}

#[test]
fn a_hidden_one_hears_of_the_layout_of_its_own_tab_only() {
    assert!(wants(&hidden(), "%layout-change @4 b25d,80x24,0,0,1 b25d,80x24,0,0,1 *"));
    assert!(!wants(&hidden(), "%layout-change @5 b25d,80x24,0,0,1 b25d,80x24,0,0,1 *"));
}

#[test]
fn a_hidden_one_hears_of_terminals_and_not_of_control_clients() {
    for kind in ["%client-session-changed", "%client-detached"] {
        assert!(wants(&hidden(), &format!("{kind} /dev/pts/3 $1 main")), "{kind} terminal");
        assert!(!wants(&hidden(), &format!("{kind} client-4711 $1 main")), "{kind} control client");
    }
}

#[test]
fn a_hidden_one_hears_nothing_else() {
    for line in ["%window-renamed @4 x", "%window-add @7", "%paste-buffer-changed sidebar-refresh", "%sessions-changed", ""] {
        assert!(!wants(&hidden(), line), "{line:?}");
    }
}
