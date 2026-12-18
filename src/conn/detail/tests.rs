//! conn/detail.rs: what a row says in words, and the rows the details take. Names, ports and pids are synthetic.
use super::{details, status, tail, wrap};
use crate::conn::rows::{Kind, Row, State};

fn row(name: &str, kind: Kind, state: State, port: Option<u16>, start: i64) -> Row {
    Row { key: name.into(), name: name.into(), kind, state, port, start, pid: 4242, chain: vec![], fwds: vec![], tab: None, host: None }
}

#[test]
fn details_are_the_hops_each_forward_the_pid_and_the_age() {
    let mut b = row("tun-b", Kind::Tunnel, State::Degraded, Some(13390), 1000);
    (b.chain, b.fwds) = (vec!["hop-1".into()], vec![(13390, "db-1:3389".into(), false), (13391, "db-1:5432".into(), true)]);
    assert_eq!(details(&b, 1000 + 19 * 60), "via hop-1 · :13390 → db-1:3389 not bound · :13391 → db-1:5432 bound · pid 4242 · 19m");
    let mut up = row("jump", Kind::Egress, State::Up, Some(5050), 1000);
    up.fwds = vec![(5050, String::new(), true)];
    assert_eq!(details(&up, 1000 + 6 * 86400), ":5050 bound · pid 4242 · 6d");
    let mut down = row("tun-c", Kind::Tunnel, State::Down, Some(5053), 0);
    (down.pid, down.fwds) = (0, vec![(5053, "socks".into(), false)]);
    assert_eq!(details(&down, 0), ":5053 → socks not bound", "no process: no pid, nothing to age");
    let mut vpn = row("wg-a", Kind::Vpn, State::Up, None, 0);
    vpn.pid = 0;
    assert_eq!(details(&vpn, 0), "vpn up", "a row with nothing more says its state");
    assert_eq!(status(&row("tun-a", Kind::Tunnel, State::Up, Some(1), 1000), 1000 + 61), "up 1m");
}

#[test]
fn a_session_with_a_tab_says_which() {
    let mut s = row("ssh host-x", Kind::Session, State::Up, None, 1000);
    s.tab = Some(("@4".into(), "3 infra".into()));
    assert_eq!(details(&s, 1060), "pid 4242 · 1m · tab 3 infra");
}

#[test]
fn what_does_not_fit_a_row_wraps_at_its_dots_into_at_most_half_the_room() {
    let mut b = row("tun-b", Kind::Tunnel, State::Degraded, Some(13390), 1000);
    (b.chain, b.fwds) = (vec!["hop-1".into()], vec![(13390, "db-1:3389".into(), false), (13391, "db-1:5432".into(), true)]);
    assert_eq!(tail(Some(&b), 200, 9, 1000 + 19 * 60).len(), 1);
    assert_eq!(tail(Some(&b), 50, 9, 1000 + 19 * 60), ["via hop-1 · :13390 → db-1:3389 not bound", ":13391 → db-1:5432 bound · pid 4242 · 19m"]);
    assert_eq!(tail(Some(&b), 12, 6, 1000 + 19 * 60).len(), 3, "at most half of the room");
    assert_eq!(tail(Some(&b), 12, 1, 0).len(), 1, "and one row at least");
    assert!(tail(None, 50, 9, 0).is_empty());
}

#[test]
fn a_question_or_message_wraps_at_its_blanks_and_a_cut_keeps_its_end() {
    let q = "stop jump? all egress leaves through it, y/n";
    assert_eq!(wrap(q, 49, 8), [q]);
    assert_eq!(wrap(q, 20, 8), ["stop jump? all", "egress leaves", "through it, y/n"]);
    assert_eq!(wrap(q, 20, 4), ["egress leaves", "through it, y/n"], "two rows of room: the end stays");
    assert_eq!(wrap("x", 20, 0), ["x"]);
}
