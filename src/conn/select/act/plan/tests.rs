//! act/plan.rs: which row and state take which key, the question, the limits and the arguments. Names are synthetic.
use super::plan;
use crate::conn::rows::{Kind, Row, State};

fn row(name: &str, host: Option<&str>, kind: Kind, state: State) -> Row {
    Row { key: name.into(), name: name.into(), kind, state, port: None, start: 0, pid: 0, chain: vec![], fwds: vec![], tab: None,
          host: host.map(String::from) }
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|w| w.to_string()).collect()
}

fn ok(r: &Row, up: bool) -> (Vec<String>, u64, String, Option<String>) {
    let (req, question) = plan(r, up, &words(&["/x/ctl", "dir"])).unwrap();
    (req.argv, req.limit.as_secs(), req.text, question)
}

fn no(r: &Row, up: bool) -> String {
    plan(r, up, &words(&["/x/ctl"])).err().unwrap()
}

#[test]
fn u_takes_a_down_tunnel_up_in_45_s_with_each_word_an_argument_and_asks_nothing() {
    let r = row("tun-a", Some("tun-a"), Kind::Tunnel, State::Down);
    assert_eq!(ok(&r, true), (words(&["/x/ctl", "dir", "up", "tun-a"]), 45, "starting tun-a…".into(), None));
}

#[test]
fn d_takes_an_up_or_a_degraded_tunnel_down_in_15_s_after_a_question() {
    for state in [State::Up, State::Degraded] {
        let r = row("tun-a", Some("tun-a"), Kind::Tunnel, state);
        assert_eq!(ok(&r, false), (words(&["/x/ctl", "dir", "down", "tun-a"]), 15, "stopping tun-a…".into(), Some("stop tun-a? y/n".into())));
    }
}

#[test]
fn the_egress_pairs_host_names_that_all_egress_leaves_through_it() {
    let r = row("jump", Some("jump"), Kind::Egress, State::Up);
    assert_eq!(ok(&r, false).3.as_deref(), Some("stop jump? all egress leaves through it, y/n"));
    assert_eq!(ok(&row("jump", Some("jump"), Kind::Egress, State::Down), true).3, None);
}

#[test]
fn the_wrong_state_says_which_and_runs_nothing() {
    assert_eq!(no(&row("tun-a", Some("tun-a"), Kind::Tunnel, State::Up), true), "tun-a: already up");
    assert_eq!(no(&row("tun-a", Some("tun-a"), Kind::Tunnel, State::Degraded), true), "tun-a: already degraded");
    assert_eq!(no(&row("tun-a", Some("tun-a"), Kind::Tunnel, State::Down), false), "tun-a: already down");
}

#[test]
fn a_row_that_is_no_ssh_host_of_the_config_and_a_host_that_is_no_safe_argument_take_neither_key() {
    let none = [row("privoxy", None, Kind::Egress, State::Up), row("wg-a", None, Kind::Vpn, State::Up), row("ssh host-x", None, Kind::Session, State::Up)];
    for r in &none {
        assert_eq!((no(r, true), no(r, false)), (format!("{}: not an ssh host of the config", r.name), format!("{}: not an ssh host of the config", r.name)));
    }
    for odd in ["-oProxyCommand=x", "a b", "x\ny", "", "t\x1b[0m"] {
        let r = row("odd", Some(odd), Kind::Tunnel, State::Down);
        assert_eq!(no(&r, true), "odd: not an ssh host of the config", "host {odd:?}");
    }
}

#[test]
fn no_option_says_so_and_the_row_is_judged_first() {
    let r = row("tun-a", Some("tun-a"), Kind::Tunnel, State::Down);
    assert_eq!(plan(&r, true, &[]).err().unwrap(), "no @tabrail_conn_ctl (README)");
    assert_eq!(plan(&row("wg-a", None, Kind::Vpn, State::Up), true, &[]).err().unwrap(), "wg-a: not an ssh host of the config");
}
