use super::*;

/// Bytes as tmux puts them into `%output`: under 32 and the backslash as `\ooo`.
fn tmux(raw: &[u8]) -> Vec<u8> {
    raw.iter().flat_map(|&b| if b < 32 || b == b'\\' { format!("\\{b:03o}").into_bytes() } else { vec![b] }).collect()
}

fn scan(lines: &[&[u8]]) -> Vec<Report> {
    let (mut s, mut got) = (Scan::default(), vec![]);
    lines.iter().for_each(|l| s.feed(&tmux(l), |r| got.push(r)));
    got
}

fn rep(state: u8, percent: Option<u8>) -> Report {
    Report { state, percent }
}

#[test]
fn bel_and_st_end_a_report() {
    assert_eq!(scan(&[b"\x1b]9;4;1;57\x07"]), [rep(1, Some(57))]);
    assert_eq!(scan(&[b"a\r\n\x1b]9;4;2;9\x1b\\b\r\n"]), [rep(2, Some(9))]);
}

#[test]
fn a_sequence_cut_anywhere_is_read_whole() {
    let seq = b"ab\x1b]9;4;1;57\x1b\\cd";
    for at in 1..seq.len() {
        assert_eq!(scan(&[&seq[..at], &seq[at..]]), [rep(1, Some(57))], "cut at {at}");
    }
}

#[test]
fn two_in_one_line_and_one_per_line() {
    assert_eq!(scan(&[b"\x1b]9;4;1;5\x07x\x1b]9;4;1;6\x07"]), [rep(1, Some(5)), rep(1, Some(6))]);
    assert_eq!(scan(&[b"\x1b]9;4;1;5\x07", b"\x1b]9;4;0\x07"]), [rep(1, Some(5)), rep(0, None)]);
}

#[test]
fn states_with_and_without_a_percent() {
    assert_eq!(scan(&[b"\x1b]9;4;0\x07\x1b]9;4;3\x07\x1b]9;4;4;30\x07\x1b]9;4;1;\x07"]), [rep(0, None), rep(3, None), rep(4, Some(30)), rep(1, None)]);
    assert_eq!(scan(&[b"\x1b]9;4;1;250\x07\x1b]9;4;1;00000000000057\x07"]), [rep(1, Some(100)), rep(1, Some(57))]);
}

#[test]
fn another_osc_and_a_malformed_one_are_skipped() {
    let junk: [&[u8]; 9] = [b"0;title", b"9;4;7", b"9;4;5;1", b"9;4;1;x", b"9;4;1;5;5", b"9;4;", b"9;9;1;5", b"4;9;4;1;5", b"9;4;1;-5"];
    for j in junk {
        let seq = [b"\x1b]".as_slice(), j, b"\x07\x1b]9;4;1;8\x07"].concat();
        assert_eq!(scan(&[&seq]), [rep(1, Some(8))], "after {}", String::from_utf8_lossy(j));
    }
}

#[test]
fn a_long_osc_is_skipped_and_the_scan_goes_on() {
    let long = [b"\x1b]9;4;1;5;".as_slice(), &[b'z'; 100], b"\x07\x1b]9;4;1;9\x07"].concat();
    assert_eq!(scan(&[&long]), [rep(1, Some(9))]);
    let at_limit = [b"\x1b]9;4;1;7".as_slice(), &[b'0'; 57], b"\x07"].concat(); // a payload of exactly 64 bytes
    assert_eq!(scan(&[&at_limit]), [rep(1, Some(100))]);
    let over = [b"\x1b]9;4;1;7".as_slice(), &[b'0'; 58], b"\x07"].concat();
    assert_eq!(scan(&[&over]), []);
    let long_st = [b"\x1b]9;4;1;5;".as_slice(), &[b'z'; 100], b"\x1b\\\x1b]9;4;1;9\x1b\\"].concat(); // ended by ST: the same skip
    assert_eq!(scan(&[&long_st]), [rep(1, Some(9))]);
}

#[test]
fn an_aborted_string_gives_nothing_and_starts_over() {
    assert_eq!(scan(&[b"\x1b]9;4;1;5\x1b[0m\x1b]9;4;1;6\x07"]), [rep(1, Some(6))]);
    assert_eq!(scan(&[b"\x1b]9;4;1;5\x18\x07\x1b]9;4;1;6\x07"]), [rep(1, Some(6))]);
    assert_eq!(scan(&[b"\x1b]9;4;1;5\x1b\x1b]9;4;1;6\x07"]), [rep(1, Some(6))]);
    assert_eq!(scan(&[b"\x1b]9;4;1;5\x1b]9;4;1;6\x07"]), [rep(1, Some(6))]);
}

#[test]
fn text_with_backslashes_and_raw_bytes_is_no_sequence() {
    assert_eq!(scan(&[b"C:\\dir\\033]9;4;1;5\x07 \xff\xfe \\ \\1 \\18 \\0339;4;1;5\r\n"]), []);
    let mut s = Scan::default();
    let mut n = 0;
    s.feed(b"\\033]9;4;1;5\\007 \\9 \\ \xff \\03", |_| n += 1); // as tmux wrote it, a stray backslash included
    assert_eq!(n, 1);
}

#[test]
fn a_report_in_a_line_of_other_output() {
    let mut line = vec![b'x'; 5000];
    line.extend_from_slice(b"\x1b]9;4;1;42\x07");
    line.extend_from_slice(&[b'y'; 5000]);
    assert_eq!(scan(&[&line]), [rep(1, Some(42))]);
}
