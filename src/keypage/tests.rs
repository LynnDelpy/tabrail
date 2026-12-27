//! The keys page: the rows of the file, the lines they make at any width, and the keys that scroll it.
use super::{lines::{body, none, parse}, page, screen, step};
use crate::input::keys::Key;

const FILE: &str = "# a comment\n\ntmux\tTabs\tAlt+Up\troot:M-Up\tthe previous tab\ntmux\tTabs\tAlt+Down\troot:M-Down\tthe next tab\npane\tDashboard\tj / k\t-\tmove\n\
                    short\tline\nmenu\t\tw\tw\tno group\nmenu\tTabs\t\tw\tno key\nmenu\tMenu\tw\tw\tthe wait list\n";

fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut esc = false;
    for c in s.chars() {
        match (esc, c) {
            (_, '\x1b') => esc = true,
            (true, 'm') => esc = false,
            (false, c) => out.push(c),
            _ => {}
        }
    }
    out
}

#[test]
fn a_row_has_five_tab_separated_fields_a_group_and_a_key_and_nothing_else_is_one() {
    let rows = parse(FILE);
    let got: Vec<(&str, &str, &str)> = rows.iter().map(|r| (r.group, r.key, r.what)).collect();
    assert_eq!(got, [("Tabs", "Alt+Up", "the previous tab"), ("Tabs", "Alt+Down", "the next tab"), ("Dashboard", "j / k", "move"), ("Menu", "w", "the wait list")]);
    assert!(parse("").is_empty() && parse("# only\n\n").is_empty() && parse("a b c d e\n").is_empty());
}

#[test]
fn a_line_of_four_fields_or_of_six_is_no_row_and_one_of_five_is() {
    let (four, five) = ("tmux\tTabs\tAlt+Up\tthe tab", "tmux\tTabs\tAlt+Up\troot:M-Up\tthe tab");
    assert!(parse(four).is_empty() && parse(&format!("{five}\textra")).is_empty() && parse(&format!("{five}\t")).is_empty());
    assert_eq!(parse(&format!("{four}\n{five}\n{five}\textra\n")).len(), 1);
}

#[test]
fn the_lines_are_the_groups_in_the_order_they_appear_with_one_column_of_keys() {
    let lines: Vec<String> = body(&parse(FILE), 80).iter().map(|l| plain(l)).collect();
    assert_eq!(lines[0], " Tabs");
    assert_eq!(lines[1], "   Alt+Up    the previous tab");
    assert_eq!(lines[2], "   Alt+Down  the next tab");
    assert_eq!((lines[3].as_str(), lines[4].as_str()), ("", " Dashboard"));
    assert_eq!(lines[5], "   j / k     move");
    assert_eq!((lines.len(), lines[7].as_str()), (9, " Menu"));
    assert!(body(&[], 80).is_empty());
}

#[test]
fn no_line_is_wider_than_the_page_whatever_its_width_and_the_screen_has_its_height() {
    let rows = parse(FILE);
    for width in [0, 1, 5, 12, 24, 80] {
        assert!(body(&rows, width).iter().all(|l| plain(l).chars().count() <= width), "width {width}");
    }
    for (height, width) in [(1usize, 20usize), (2, 20), (3, 12), (6, 5), (10, 24), (10, 40), (24, 80)] {
        let lines = page(&rows, ("f", true), width);
        for top in [0, lines.len().saturating_sub(height.saturating_sub(2))] {
            let s = screen(&lines, top, (height, width));
            assert_eq!(s.split("\r\n").count(), height.max(2), "{height} rows");
            assert!(s.split("\r\n").all(|l| plain(l).chars().count() < width.max(1)), "{height}x{width} from {top}");
        }
    }
}

#[test]
fn the_title_says_which_lines_show_and_the_last_row_is_the_footer() {
    let rows = parse(FILE);
    let lines = body(&rows, 79);
    let s = screen(&lines, 2, (6, 80));
    let rows: Vec<&str> = s.split("\r\n").collect();
    assert_eq!((rows.len(), rows[0]), (6, " tabrail keys   3-6 of 9"));
    assert!(rows[5].starts_with(" q Esc close   j k wheel scroll") && rows[1] == lines[2]);
}

#[test]
fn the_keys_scroll_by_a_line_a_page_or_to_an_end_and_stop_there_and_q_and_esc_leave() {
    let (room, len) = (10, 25);
    assert_eq!(step(0, Key::Up, room, len), Some(0));
    assert_eq!(step(3, Key::Up, room, len), Some(2));
    assert_eq!(step(3, Key::ArrowDown, room, len), Some(4));
    assert_eq!(step(15, Key::Down, room, len), Some(15));
    assert_eq!(step(0, Key::Char(' '), room, len), Some(10));
    assert_eq!(step(10, Key::Char(' '), room, len), Some(15));
    assert_eq!(step(12, Key::Char('b'), room, len), Some(2));
    assert_eq!((step(7, Key::Char('g'), room, len), step(7, Key::Char('G'), room, len)), (Some(0), Some(15)));
    assert_eq!((step(4, Key::Esc, room, len), step(4, Key::Char('q'), room, len)), (None, None));
    assert_eq!((step(4, Key::Char('x'), room, len), step(4, Key::In, room, len), step(0, Key::Down, 30, 5)), (Some(4), Some(4), Some(0)));
}

#[test]
fn a_page_with_no_rows_says_which_file_and_why_and_is_cut_at_the_width() {
    assert_eq!(none("/x/tabrail-keys.list", false, 80), [" no list: /x/tabrail-keys.list"]);
    assert_eq!(none("/x/tabrail-keys.list", true, 80), [" no rows in /x/tabrail-keys.list"]);
    assert_eq!(none("/x/tabrail-keys.list", false, 9), [" no list:"]);
    assert!(parse("# only a comment\n").is_empty());
    assert_eq!(page(&[], ("/x", false), 80), [" no list: /x"]);
    assert_eq!(page(&parse(FILE), ("/x", true), 80).len(), 9);
}
