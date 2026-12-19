//! conn/rows.rs: which rows there are, in which state and order. Names, ports and pids are synthetic.
use super::{build, In, Kind, Row, State};
use crate::conn::{config::parse, procs::Proc};
use std::collections::{HashMap, HashSet};

const CONFIG: &str = "Host tun-a\n DynamicForward 5051\nHost tun-b\n LocalForward 13390 db-1:3389\n LocalForward 13391 db-1:5432\n ProxyJump hop-1\n\
                      Host tun-c\n DynamicForward 5053\nHost jump\n DynamicForward 5050\nHost hop-1\n";

fn ssh(pid: u32, dest: &str, helper: bool) -> Proc {
    Proc { pid, name: "ssh".into(), dest: dest.into(), helper, start: 1000 + pid as i64 }
}

fn rows(procs: Vec<Proc>, held: &[(u32, &[u16])], vpns: &[(&str, bool)]) -> Vec<Row> {
    rows_in(CONFIG, procs, held, vpns)
}

fn rows_in(config: &str, procs: Vec<Proc>, held: &[(u32, &[u16])], vpns: &[(&str, bool)]) -> Vec<Row> {
    let hosts = parse(config);
    let held: HashMap<u32, Vec<u16>> = held.iter().map(|(p, v)| (*p, v.to_vec())).collect();
    let listening: HashSet<u16> = held.values().flatten().copied().collect();
    let vpns: Vec<(String, bool)> = vpns.iter().map(|(n, u)| (n.to_string(), *u)).collect();
    let tabs = HashMap::from([(30, ("@4".to_string(), "3 infra".to_string()))]);
    let egress = [("jump".to_string(), 5050), ("privoxy".to_string(), 8118)];
    build(&In { hosts: &hosts, egress: &egress, procs: &procs, held: &held, listening: &listening, vpns: &vpns, tabs: &tabs })
}

fn names(r: &[Row]) -> Vec<String> {
    r.iter().map(|r| r.name.clone()).collect()
}

fn state(r: &[Row], name: &str) -> State {
    r.iter().find(|r| r.name == name).unwrap().state
}

#[test]
fn a_tunnel_is_up_degraded_or_down_by_its_process_and_the_ports_it_holds() {
    let r = rows(vec![ssh(10, "tun-a", false), ssh(11, "tun-b", false)], &[(10, &[5051]), (11, &[13390])], &[]);
    assert!(state(&r, "tun-a") == State::Up && state(&r, "tun-b") == State::Degraded && state(&r, "tun-c") == State::Down);
    let b = r.iter().find(|r| r.name == "tun-b").unwrap();
    assert_eq!(b.fwds.iter().map(|f| (f.0, f.2)).collect::<Vec<_>>(), [(13390, true), (13391, false)]);
    assert_eq!((b.chain.as_slice(), b.pid, b.port), (["hop-1".to_string()].as_slice(), 11, Some(13390)));
}

#[test]
fn the_egress_pair_comes_first_down_ones_last_and_the_rest_by_name() {
    let r = rows(vec![ssh(10, "tun-a", false), ssh(40, "tun-c", false), ssh(20, "box-9", false)], &[(10, &[5051, 5050]), (40, &[5053])], &[("wg-a", true), ("tun0", false)]);
    assert_eq!(names(&r), ["jump", "privoxy", "ssh box-9", "tun-a", "tun-c", "wg-a", "tun-b", "tun0"]);
    assert!(state(&r, "jump") == State::Up && state(&r, "privoxy") == State::Down);
}

#[test]
fn the_egress_pairs_host_is_not_a_second_row_and_its_holder_gives_the_age() {
    let r = rows(vec![ssh(10, "jump", false)], &[(10, &[5050])], &[]);
    assert_eq!(r.iter().filter(|r| r.name == "jump").count(), 1);
    assert_eq!((r[0].pid, r[0].start), (10, 1010));
}

#[test]
fn a_w_helper_has_no_row_and_a_session_is_an_ssh_to_any_other_host() {
    let r = rows(vec![ssh(10, "hop-1", true), ssh(30, "hop-1", false), ssh(31, "host-x", false)], &[], &[]);
    assert_eq!(names(&r).iter().filter(|n| n.starts_with("ssh ")).count(), 2, "{:?}", names(&r));
    let s = r.iter().find(|r| r.pid == 30).unwrap();
    assert!(s.kind == Kind::Session && s.tab == Some(("@4".into(), "3 infra".into())));
    assert_eq!(r.iter().find(|r| r.pid == 31).unwrap().tab, None);
}

#[test]
fn a_vpn_is_up_or_down_and_no_interface_is_no_row() {
    assert_eq!(rows(vec![], &[], &[]).iter().filter(|r| r.kind == Kind::Vpn).count(), 0);
    let r = rows(vec![], &[], &[("wg-a", true), ("wg-b", false)]);
    assert!(state(&r, "wg-a") == State::Up && state(&r, "wg-b") == State::Down);
}

#[test]
fn a_host_is_matched_by_its_config_spelling_whatever_the_case_and_with_its_domain() {
    let cfg = "Host Tun-D\n DynamicForward 5054\nHost host-q.example\n DynamicForward 5055\n";
    let r = rows_in(cfg, vec![ssh(10, "tun-d", false), ssh(11, "host-q.example", false)], &[(10, &[5054]), (11, &[5055])], &[]);
    assert!(state(&r, "Tun-D") == State::Up && state(&r, "host-q.example") == State::Up, "{:?}", names(&r));
    assert!(!names(&r).iter().any(|n| n.starts_with("ssh ")), "neither is a session: {:?}", names(&r));
    let s = rows_in(cfg, vec![ssh(12, "host-q.example.org", false)], &[], &[]);
    assert!(names(&s).contains(&"ssh host-q".to_string()), "a session's name has no domain: {:?}", names(&s));
}

#[test]
fn of_two_ssh_to_a_host_the_one_holding_its_ports_is_the_tunnel() {
    let r = rows(vec![ssh(9, "tun-a", false), ssh(10, "tun-a", false)], &[(10, &[5051])], &[]);
    let a = r.iter().find(|r| r.name == "tun-a").unwrap();
    assert!(a.state == State::Up && a.pid == 10, "an interactive ssh older than the tunnel holds nothing");
    let two = rows(vec![ssh(9, "tun-a", false), ssh(10, "tun-a", false)], &[(9, &[5051]), (10, &[5051])], &[]);
    assert_eq!(two.iter().find(|r| r.name == "tun-a").unwrap().pid, 9, "equal: the oldest");
}

#[test]
fn only_a_host_of_the_config_has_a_host_a_tunnel_and_an_egress_name_that_is_one() {
    let r = rows(vec![ssh(30, "hop-1", false), ssh(31, "host-x", false)], &[], &[("wg-a", true)]);
    let host = |n: &str| r.iter().find(|r| r.name == n).unwrap().host.clone();
    assert_eq!((host("tun-a"), host("jump")), (Some("tun-a".into()), Some("jump".into())));
    assert_eq!([host("privoxy"), host("ssh host-x"), host("ssh hop-1"), host("wg-a")], [None, None, None, None]);
}
