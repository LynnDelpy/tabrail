//! draw/view.rs: the marker counts, the rows beside their lines, a fold and the dashboard, at every offset.
use super::world::{draw, plain, text, world, N};
use crate::draw::Row;

#[test]
fn the_markers_count_the_rows_out_of_view_the_ones_they_stand_on_too_at_every_offset() {
    for height in 6..=57 {
        for at in 0..=N + 3 {
            let s = draw(&world(0, false), &[], height, (at, false));
            let t = text(&s);
            let more: usize = t.iter().filter(|l| l.contains("more")).map(|l| l.split_whitespace().nth(1).unwrap().parse::<usize>().unwrap()).sum();
            let shown = s.rows.iter().filter(|r| !matches!(r, Row::Nothing)).count();
            assert_eq!(more + shown, 40 + 8, "{height} high at {at}: {t:?}");
            assert!(s.rows.len() == t.len() || height > 56, "rows are the lines' and a dummy: {height} {at}");
        }
    }
}

#[test]
fn with_the_dashboard_pinned_the_counts_and_the_rows_still_add_up_at_every_offset() {
    for height in 7..=60 {
        for at in 0..=N + 3 {
            let s = draw(&world(0, true), &[], height, (at, false));
            let t = text(&s);
            let more: usize = t.iter().filter(|l| l.contains("more")).map(|l| l.split_whitespace().nth(1).unwrap().parse::<usize>().unwrap()).sum();
            let shown = s.rows.iter().filter(|r| !matches!(r, Row::Nothing)).count();
            assert_eq!((more + shown, t.len() == height || height > 57), (40 + 8 + 1, true), "{height} high at {at}: {t:?}");
            assert!(t[1].contains("dashboard"), "{height} {at}");
        }
    }
}

#[test]
fn a_pane_of_a_few_lines_or_columns_draws_what_it_can_and_nothing_wider() {
    for height in 1..=6 {
        for at in [0, 3, 500] {
            assert_eq!(draw(&world(5, true), &[], height, (at, true)).lines.len(), height, "{height} high at {at}");
        }
    }
    for width in 2..=12 { // a column less has no room for a glyph
        let (all, groups) = (world(0, false), crate::groups::read(&(1..=8).map(|i| format!("g{i} #4f4821 ✚\n")).collect::<String>()));
        let s = crate::draw::screen(&all, &groups, &Default::default(), &crate::timer::Timers::parse(""), "", (width, 25), 0, crate::draw::view::Scroll { at: 10, follow: false });
        let marks: Vec<usize> = s.lines.iter().map(|l| plain(l)).filter(|l| l.contains('▲') || l.contains('▼')).map(|l| l.chars().count()).collect();
        assert!(marks.len() == 2 && marks.iter().all(|&c| c <= width), "{width} wide: {marks:?}");
    }
}

#[test]
fn every_row_is_the_line_drawn_beside_it_at_every_offset() {
    for at in (0..=N).step_by(3) {
        let (s, all) = (draw(&world(0, false), &[], 25, (at, false)), world(0, false));
        for (i, line) in text(&s).iter().enumerate().take(24) {
            match &s.rows[i + 1] {
                Row::Tab(id) => assert!(line.contains(&all.iter().find(|t| &t.id == id).unwrap().name), "{at}: {i} {line}"),
                Row::Group(g, ..) => assert!(line.contains(g.as_str()), "{at}: {i} {line}"),
                Row::Nothing => assert!(line.is_empty() || line.contains("more"), "{at}: {i} {line}"),
                Row::Agent(_) => panic!("{at}: {i} {line}: no agents block in this world (screen draws none)"),
            }
        }
    }
}

#[test]
fn a_fold_above_the_view_clamps_the_offset_to_the_shorter_list() {
    let t = text(&draw(&world(0, false), &["g1", "g2", "g3", "g4"], 25, (30, false)));
    assert!(t[23].contains("t40") && t[1].contains("▲") && !t.concat().contains('▼'), "{t:?}");
}

#[test]
fn the_dashboards_row_and_the_header_stay_at_every_offset() {
    for at in [0, 10, 500] {
        let t = text(&draw(&world(0, true), &[], 25, (at, false)));
        assert!(t[0].is_empty() && t[1].contains("dashboard") && t[2].contains("more") == (at > 0), "{at}: {t:?}");
    }
}
