//! conn/procs/mark.rs: the test-only filter changes nothing unless it is set, and then keeps a word's owners only.
use super::holds;

fn w(s: &str) -> Vec<String> {
    s.split(' ').map(String::from).collect()
}

#[test]
fn unset_or_empty_keeps_every_process() {
    assert!(holds(None, &w("ssh -N tun-a")));
    assert!(holds(Some(""), &w("ssh -N tun-a")));
}

#[test]
fn set_keeps_the_processes_that_carry_the_word_whole() {
    assert!(holds(Some("tt-1"), &w("ssh -N tun-a tt-1")));
    assert!(holds(Some("tt-1"), &w("proxy-a tt-1")));
    assert!(!holds(Some("tt-1"), &w("ssh -N tun-a")), "a real session carries none");
    assert!(!holds(Some("tt-1"), &w("ssh tun-a tt-10")), "a word, not a prefix");
}
