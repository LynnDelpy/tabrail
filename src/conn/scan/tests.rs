//! conn/scan.rs: the option that names the egress pair.
use super::egress;

#[test]
fn the_option_names_the_pair_and_a_default_stands_in_for_none() {
    let d = [("jump".to_string(), 5050), ("privoxy".to_string(), 8118)];
    assert_eq!(egress("tun-a:5051 proxy-1:3128"), [("tun-a".to_string(), 5051), ("proxy-1".to_string(), 3128)]);
    for none in ["", "   ", "jump", ":5050", "jump:0", "jump:x", "jump:70000"] {
        assert_eq!(egress(none), d, "{none:?}");
    }
    assert_eq!(egress("bad tun-a:5051"), [("tun-a".to_string(), 5051)], "a word that is none is skipped");
    assert_eq!(egress("jump:5050 jump:5051 b:1"), [("jump".to_string(), 5050), ("b".to_string(), 1)], "a name once");
}
