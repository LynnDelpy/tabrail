//! draw.rs `screen_with`: the block pinned over the groups, and with no block the lines of `screen`, byte for byte.
use super::{chat, plain, ON};
use crate::draw::{screen, screen_with, view::Scroll, Row, Screen};
use crate::{groups::read, model::Tab, timer::Timers};

fn world(shell_tabs: usize, dash: bool) -> Vec<Tab> {
    let mut all = vec![chat(1, "api", "claude", ("waiting", "", "", "")), chat(2, "web", "claude", ("writing", "", "", "")), chat(3, "old", "claude", ("done", "", "", "1"))];
    all[2].group = "other".into();
    all.extend((0..shell_tabs).map(|i| { let mut t = chat(10 + i, &format!("sh{i}"), "zsh", ("", "", "", "")); t.group = "other".into(); t }));
    if dash {
        let mut d = chat(99, "dashboard", "zsh", ("", "", "", ""));
        (d.dash, d.group) = (true, String::new());
        all.push(d);
    }
    all
}

fn draw(all: &[Tab], height: usize, show: bool, at: usize) -> Screen {
    let groups = read("proj #4f4821 ✚\nother #5e3f53 ✚\n");
    let (size, scroll) = ((30, height), Scroll { at, follow: false });
    if show { screen_with(all, &groups, &Default::default(), &Timers::parse(""), "", size, 1000, scroll, ON) } else { screen(all, &groups, &Default::default(), &Timers::parse(""), "", size, 1000, scroll) }
}

fn kinds(s: &Screen) -> Vec<String> {
    s.rows.iter().map(|r| match r { Row::Nothing => "-".into(), Row::Tab(i) => format!("tab {i}"), Row::Agent(i) => format!("agent {i}"), Row::Group(g, ..) => format!("group {g}") }).collect()
}

#[test]
fn off_a_small_pane_and_no_chat_draw_the_lines_screen_draws() {
    let (chats, shells) = (world(5, true), vec![chat(1, "sh", "zsh", ("", "", "", ""))]);
    for (all, height, show) in [(&chats[..], 40, false), (&chats[..], 19, true), (&shells[..], 40, true), (&chats[..0], 40, true)] {
        let (a, b) = (draw(all, height, show, 0), draw(all, height, false, 0));
        let (ka, kb) = (kinds(&a), kinds(&b));
        assert_eq!((a.lines, ka, a.top, a.below), (b.lines, kb, b.top, b.below), "{height} rows, show {show}, {} tabs", all.len());
    }
}

#[test]
fn the_block_stands_under_the_dashboards_row_and_projects_stands_where_the_blank_stood() {
    let s = draw(&world(0, true), 40, true, 0);
    let text: Vec<String> = s.lines.iter().map(|l| plain(l).trim_end().to_string()).collect();
    assert_eq!(text[..3], ["", " ▦ dashboard", " AGENTS"], "{text:?}");
    assert_eq!((text[6].as_str(), text[7].trim_start().chars().next(), s.top, s.below), (" PROJECTS", Some('▾'), 7, 8), "the first group follows with no blank: {text:?}");
    assert!(matches!(&s.rows[8], Row::Group(g, ..) if g == "proj") && matches!(&s.rows[7], Row::Nothing));
    assert_eq!(text[8..12].iter().filter(|l| l.is_empty()).count(), 1, "the second top-level group still has its blank before it: {text:?}");
    let off = draw(&world(0, true), 40, false, 0);
    assert_eq!((off.top, off.below, plain(&off.lines[2])), (2, 3, "".to_string()), "no block: the blank row under the dashboard");
}

#[test]
fn a_scrolled_list_leaves_the_block_where_it_is_and_the_row_under_it_is_the_lists() {
    let all = world(30, false);
    let (still, moved) = (draw(&all, 30, true, 0), draw(&all, 30, true, 10));
    assert_eq!(still.lines[..still.top], moved.lines[..moved.top], "the pinned lines");
    assert_eq!((moved.top, kinds(&moved)[..moved.top + 1] == kinds(&still)[..still.top + 1]), (6, true));
    assert!(plain(&moved.lines[moved.top]).contains('▲') && moved.view.at == 10 && moved.view.max > 10, "{:?}", moved.lines);
}

#[test]
fn with_the_block_on_every_row_is_the_line_drawn_beside_it_at_every_offset() {
    let mut all = world(30, false);
    all.push(chat(90, "gate", "claude", ("writing", "", "2;/r", "")));
    let max = draw(&all, 30, true, 0).view.max;
    assert!(max > 12, "a list that scrolls: {max}");
    for at in (0..=max).step_by(3) {
        let s = draw(&all, 30, true, at);
        for (i, line) in s.lines.iter().map(|l| plain(l)).enumerate().take(29) {
            let named = |id: &str| all.iter().find(|t| t.id == id).is_some_and(|t| line.contains(&t.name));
            let ok = match &s.rows[i + 1] {
                Row::Tab(id) => named(id),
                Row::Agent(id) => named(id) || line.contains("blocked"),
                Row::Group(g, ..) => line.contains(g.as_str()),
                Row::Nothing => line.trim().is_empty() || ["AGENTS", "PROJECTS", "more"].iter().any(|w| line.contains(w)),
            };
            assert!(ok, "offset {at}, row {}: {line:?}", i + 1);
        }
        assert!(s.rows[1..=s.top].iter().all(|r| !matches!(r, Row::Tab(_) | Row::Group(..))), "offset {at}: the pinned rows are the block's alone");
    }
}
