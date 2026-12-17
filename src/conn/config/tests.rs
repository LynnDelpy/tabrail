//! conn/config.rs: what the text of a config gives. Names are synthetic.
use super::{chain, parse};

const TEXT: &str = "\
# a comment
ForwardAgent yes
Host tun-a
    HostName 10.9.0.1
    DynamicForward 5051
Host tun-b tun-b2
    LocalForward 13390 localhost:3389
    LocalForward 127.0.0.1:13391 db-1:5432
    ProxyJump me@hop-1:2222,hop-2
Host hop-1
  ProxyJump hop-0
Host hop-0
Host *.corp tun-*
    DynamicForward 9999
Match host x
    LocalForward 1 y:1
host=Tun-c
    dynamicforward = [::1]:5052
    ProxyJump none
";

#[test]
fn a_host_has_the_ports_it_binds_and_its_hops() {
    let h = parse(TEXT);
    let by = |n: &str| h.iter().find(|h| h.name == n).unwrap();
    assert_eq!(by("tun-a").fwds.iter().map(|f| (f.port, f.to.as_str())).collect::<Vec<_>>(), [(5051, "socks")]);
    assert_eq!(by("tun-b").fwds.iter().map(|f| (f.port, f.to.as_str())).collect::<Vec<_>>(), [(13390, "localhost:3389"), (13391, "db-1:5432")]);
    assert_eq!(by("tun-b").jump, ["hop-1", "hop-2"]);
    assert_eq!(by("tun-b2").fwds.len(), 2, "one block, two names");
    assert_eq!(by("Tun-c").fwds[0].port, 5052, "the key in any case, `=` for a space, a bracketed bind address");
    assert!(by("Tun-c").jump.is_empty() && by("hop-0").fwds.is_empty());
}

#[test]
fn a_wildcard_a_match_and_what_comes_before_the_first_host_belong_to_no_host() {
    let h = parse(TEXT);
    assert!(h.iter().all(|h| !h.name.contains('*') && h.name != "x"));
    assert_eq!(h.iter().map(|h| h.fwds.len()).sum::<usize>(), 1 + 2 + 2 + 1);
}

#[test]
fn a_chain_runs_through_each_hops_own_hops_first() {
    let h = parse(TEXT);
    assert_eq!(chain(&h, "tun-b"), ["hop-0", "hop-1", "hop-2"]);
    assert!(chain(&h, "tun-a").is_empty() && chain(&h, "nobody").is_empty());
    let loops = parse("Host a\nProxyJump b\nHost b\nProxyJump a\n");
    assert!(chain(&loops, "a").len() <= 2, "a loop ends");
}

#[test]
fn a_control_character_in_the_config_never_reaches_a_name() {
    let h = parse("Host tun-a\u{1b}[2J\n\tProxyJump hop\u{7}-1\n DynamicForward\t5051\n");
    assert_eq!((h[0].name.as_str(), h[0].jump.as_slice(), h[0].fwds.len()), ("tun-a[2J", ["hop-1".to_string()].as_slice(), 1));
}

#[test]
fn nothing_is_no_hosts() {
    assert!(parse("").is_empty() && parse("Host\n").is_empty() && parse("LocalForward 1 a:1\n").is_empty());
}
