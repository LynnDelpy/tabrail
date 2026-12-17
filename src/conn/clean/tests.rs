//! conn/clean.rs: what a terminal would obey is gone, the words stay.
use super::clean;

#[test]
fn escapes_and_controls_go_and_tabs_become_spaces() {
    assert_eq!(clean("host-x\u{1b}[2J\u{7}\r"), "host-x[2J");
    assert_eq!(clean("Host\ttun-a"), "Host tun-a");
    assert_eq!(clean("ssh → tun-a ▲"), "ssh → tun-a ▲");
}
