//! conn/screen.rs: the rows, the last row, the details. Colour sequences are stripped before comparing; names are synthetic.
use super::screen;
use crate::conn::detail::tail;
use crate::conn::rows::{Kind, Row, State};

fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for e in chars.by_ref() {
                if e == 'm' { break }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn row(name: &str, kind: Kind, state: State, port: Option<u16>, start: i64) -> Row {
    Row { key: name.into(), name: name.into(), kind, state, port, start, pid: 4242, chain: vec![], fwds: vec![], tab: None, host: None }
}

fn some() -> Vec<Row> {
    let mut b = row("tun-b", Kind::Tunnel, State::Degraded, Some(13390), 1000);
    (b.chain, b.fwds) = (vec!["hop-1".into()], vec![(13390, "db-1:3389".into(), false), (13391, "db-1:5432".into(), true)]);
    vec![row("jump", Kind::Egress, State::Up, Some(5050), 1000), row("privoxy", Kind::Egress, State::Down, Some(8118), 0), b,
         row("tun-c", Kind::Tunnel, State::Down, Some(5053), 0), row("wg-a", Kind::Vpn, State::Up, None, 0),
         row("ssh host-x", Kind::Session, State::Up, None, 1000)]
}

fn lines(rows: &[Row], sel: (usize, usize, bool), detail: bool, size: (usize, usize)) -> Vec<String> {
    let now = 1000 + 19 * 60;
    let t = tail(rows.get(sel.0).filter(|_| detail), size.0.saturating_sub(1), size.1, now);
    screen(rows, sel, &t, size, now).iter().map(|l| plain(l)).collect()
}

#[test]
fn a_row_reads_mark_name_port_and_state_with_the_age() {
    let l = lines(&some(), (0, 0, false), false, (60, 9));
    assert_eq!(l.len(), 9);
    assert!(l[0].starts_with("  ▲  jump") && l[0].contains(":5050") && l[0].trim_end().ends_with("up 19m"), "{:?}", l[0]);
    assert!(l[1].starts_with("  ▼  privoxy") && l[1].trim_end().ends_with("down"), "{:?}", l[1]);
    assert!(l[2].contains(":13390") && l[2].trim_end().ends_with("degraded 19m"), "{:?}", l[2]);
    assert!(l[4].trim_end().ends_with("vpn up") && l[5].trim_end().ends_with("session 19m"), "{:?} {:?}", l[4], l[5]);
}

#[test]
fn the_mark_is_on_the_selected_row_only_while_the_panel_holds_the_keyboard() {
    assert!(lines(&some(), (1, 0, true), false, (60, 9))[1].starts_with("❯ "));
    assert!(!lines(&some(), (1, 0, false), false, (60, 9)).iter().any(|l| l.contains('❯')));
}

#[test]
fn the_last_row_counts_and_says_how_many_rows_have_no_room() {
    let l = lines(&some(), (0, 0, false), false, (50, 4));
    assert!(l[3].starts_with("3 up  1 degraded  2 down"), "{:?}", l[3]);
    assert!(l[3].ends_with("+3 more"), "{:?}", l[3]);
}

#[test]
fn enter_puts_the_details_of_the_selected_row_on_the_last_row_when_it_fits() {
    let l = lines(&some(), (2, 0, true), true, (90, 8));
    assert_eq!(l[7].trim_end(), "via hop-1 · :13390 → db-1:3389 not bound · :13391 → db-1:5432 bound · pid 4242 · 19m");
}

#[test]
fn no_line_is_wider_than_the_pane_less_its_last_column_and_a_sliver_keeps_its_height() {
    for width in [0, 1, 5, 24, 30, 60, 100] {
        for height in [0, 1, 2, 5, 9] {
            for detail in [false, true] {
                let l = lines(&some(), (2, 0, true), detail, (width, height));
                assert_eq!(l.len(), height, "{width}x{height}");
                assert!(l.iter().all(|l| l.chars().count() < width.max(1)), "{width}x{height}: {l:?}");
            }
        }
    }
}

#[test]
fn details_too_long_for_a_row_wrap_at_their_dots_into_the_rows_above_the_last() {
    let l = lines(&some(), (2, 0, true), true, (50, 9));
    assert_eq!(l.len(), 9);
    assert_eq!(l[7].trim_end(), "via hop-1 · :13390 → db-1:3389 not bound", "{l:?}");
    assert_eq!(l[8].trim_end(), ":13391 → db-1:5432 bound · pid 4242 · 19m");
    assert!(l[0].starts_with("  ▲  jump") && l[2].starts_with("❯ "), "the rows above stay, ❯ among them: {l:?}");
    assert_eq!(tail(some().get(2), 12, 6, 1000 + 19 * 60).len(), 3, "at most half of the room");
    assert!(tail(None, 50, 9, 0).is_empty());
}
