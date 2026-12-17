//! conn/procs.rs: the words of a command line and the host in them. The names are synthetic.
use super::{ancestors, scan, ssh, words};

fn w(s: &str) -> Vec<String> {
    s.split(' ').map(String::from).collect()
}

#[test]
fn the_host_is_the_first_word_that_is_no_option_and_no_options_value() {
    assert_eq!(ssh(&w("ssh -o BatchMode=yes tun-a")), ("tun-a".into(), false));
    assert_eq!(ssh(&w("ssh -N -i /tmp/key-x -p 2222 me@host-x.example uptime")).0, "host-x.example", "the user is dropped, the domain kept");
    assert_eq!(ssh(&w("ssh ssh://me@[::1]:2222")).0, "::1");
    assert_eq!(ssh(&w("ssh -vNL5051:localhost:80 -J hop-1 tun-b")).0, "tun-b");
    assert_eq!(ssh(&w("ssh -NL 5051:localhost:80 tun-b")).0, "tun-b", "a bundle ending in an option takes the next word");
    assert_eq!(ssh(&w("ssh -tt host-x")).0, "host-x");
    assert_eq!(ssh(&w("ssh host-x\u{1b}[2J")).0, "host-x[2J", "an escape in a command line is no escape on the screen");
    assert_eq!(ssh(&w("ssh -N")).0, "");
}

#[test]
fn a_w_option_marks_a_jump_hosts_plumbing() {
    assert_eq!(ssh(&w("ssh -W [10.9.0.1]:22 hop-1")), ("hop-1".into(), true));
    assert_eq!(ssh(&w("ssh -o ProxyCommand=none -W10.9.0.1:22 hop-1")), ("hop-1".into(), true));
    assert!(!ssh(&w("ssh -N hop-1 -W")).1, "after the host it is the remote command's");
}

#[test]
fn words_come_from_nul_separated_arguments_or_one_title_with_spaces() {
    assert_eq!(words(b"ssh\0-o\0A B\0tun-a\0"), ["ssh", "-o", "A B", "tun-a"]);
    assert_eq!(words(b"ssh -o BatchMode=yes tun-a"), ["ssh", "-o", "BatchMode=yes", "tun-a"]);
    assert!(words(b"").is_empty());
}

#[test]
fn this_test_process_has_a_parent_and_no_ssh_of_its_own() {
    assert!(!ancestors(std::process::id()).is_empty());
    assert!(scan(0, &[]).iter().all(|p| p.name == "ssh" && p.pid != std::process::id()));
}
