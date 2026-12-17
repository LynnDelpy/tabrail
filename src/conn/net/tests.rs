//! conn/net.rs: the listening sockets of this very process are found by port and by who holds them.
use super::{held, listening, vpns, vpns_in};
use std::net::TcpListener;

#[test]
fn a_listening_socket_is_found_by_its_port_and_by_the_process_that_holds_it() {
    let on = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = on.local_addr().unwrap().port();
    let table = listening();
    assert!(table.values().any(|p| *p == port));
    assert!(held(std::process::id(), &table).contains(&port));
    drop(on);
    assert!(!held(std::process::id(), &listening()).contains(&port));
}

#[test]
fn an_ipv6_and_a_wildcard_listener_count_too() {
    let (a, b) = (TcpListener::bind("[::1]:0"), TcpListener::bind("0.0.0.0:0").unwrap());
    let held_now = held(std::process::id(), &listening());
    assert!(held_now.contains(&b.local_addr().unwrap().port()));
    if let Ok(a) = a {
        assert!(held_now.contains(&a.local_addr().unwrap().port()));
    }
}

#[test]
fn a_process_that_is_not_there_holds_nothing() {
    assert!(held(u32::MAX, &listening()).is_empty());
    let _ = vpns(); // reads the machine's own interfaces: it must not panic
}

#[test]
fn a_vpn_interface_is_up_with_its_flags_up_and_running_and_nothing_else_is_one() {
    let dir = std::env::temp_dir().join(format!("tabrail-net-test-{}", std::process::id()));
    for (name, flags) in [("wg-a", "0x80d1"), ("wg-b", "0x1002"), ("tun9", "0x1091"), ("eth0", "0x1043"), ("tailscale0", "0x80d1"), ("tunl0", "0x80d1")] {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        std::fs::write(dir.join(name).join("flags"), format!("{flags}\n")).unwrap();
    }
    std::fs::create_dir_all(dir.join("ppp0")).unwrap(); // no flags file: down
    let got = vpns_in(dir.to_str().unwrap());
    let _ = std::fs::remove_dir_all(&dir);
    let want: Vec<(String, bool)> = [("ppp0", false), ("tailscale0", true), ("tun9", false), ("wg-a", true), ("wg-b", false)].iter().map(|(n, u)| (n.to_string(), *u)).collect();
    assert_eq!(got, want);
    assert!(vpns_in("/no/such/dir").is_empty());
}
