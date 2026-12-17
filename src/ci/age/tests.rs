//! ci/age.rs: the two time formats.
use super::{ago, elapsed};

#[test]
fn a_run_has_run_3m12s() {
    assert_eq!((elapsed(0).as_str(), elapsed(45).as_str(), elapsed(192).as_str(), elapsed(64).as_str(), elapsed(3720).as_str()),
               ("0s", "45s", "3m12s", "1m04s", "1h02m"));
    assert_eq!(elapsed(-5), "0s");
}

#[test]
fn data_is_2m_old() {
    assert_eq!((ago(5).as_str(), ago(125).as_str(), ago(7300).as_str(), ago(200000).as_str()), ("5s", "2m", "2h", "2d"));
}
