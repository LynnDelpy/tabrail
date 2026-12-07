//! tree.rs: the guides' colour (their parent's hue, brighter than its band, on the sidebar's
//! background, a subgroup's band from its arrow) and a narrow sidebar (the name cut, never the guides).
use super::{raw, text, FOLDED, KUNDEN, TABS, TIME};
use crate::draw::{fg, tree::{colour, walk}};
use crate::{groups::read, head};
use std::collections::HashSet;

/// The guides in a row as drawn: each one's character and foreground.
fn guides(line: &str) -> Vec<(char, [f64; 3])> {
    line.split("\x1b[38;2;").skip(1).filter_map(|s| {
        let (rgb, rest) = s.split_once('m')?;
        let c = rest.chars().next().filter(|c| "│├└".contains(*c))?;
        let v: Vec<f64> = rgb.split(';').filter_map(|n| n.parse().ok()).collect();
        Some((c, [v[0], v[1], v[2]]))
    }).collect()
}

fn hue([r, g, b]: [f64; 3]) -> f64 {
    let (max, d) = (r.max(g).max(b), r.max(g).max(b) - r.min(g).min(b));
    let h = if max == r { (g - b) / d } else if max == g { 2.0 + (b - r) / d } else { 4.0 + (r - g) / d };
    (h * 60.0 + 360.0) % 360.0
}

#[test]
fn each_guide_has_its_parent_s_hue_brighter_than_its_band() {
    let (rows, kunden) = (raw(KUNDEN, &TABS, &FOLDED, &TIME, 32), [79.0, 72.0, 33.0]); // #4f4821
    for line in &rows[1..] { // column 0 of Kunden's tree: Kunden's olive, its brightest channel 200 against 79
        let (c, rgb) = guides(line)[0];
        assert!(text(line).starts_with(c) && (hue(rgb) - hue(kunden)).abs() < 1.0 && rgb.contains(&200.0), "{line:?}");
    }
    let edk = &rows[1]; // ├ ▾ EDK: the guide, a blank on the sidebar's background, then EDK's tint
    assert!(edk.contains("├ \x1b[48;2;94;63;83m") && !edk[..edk.find('├').unwrap()].contains("48;2"), "{edk:?}");
    // column 2, under Köniz's arrow: Köniz's (#402f42) beside its tab, on New's ├ and Bern's └, and on
    // New's tab row (New unfolded, Bern after it)
    let open = raw(KUNDEN, &TABS, &["Winterthur", "Biel", "St.Gallen"], &TIME, 32);
    assert_eq!(text(&open[11]).trim_end(), "│ │    n");
    for (line, want) in [(&rows[9], "││"), (&rows[10], "│├"), (&rows[11], "│└"), (&open[11], "││")] {
        let g = guides(line);
        assert_eq!(g.iter().map(|g| g.0).collect::<String>(), want, "{line:?}");
        assert!((hue(g[1].1) - hue([64.0, 47.0, 66.0])).abs() < 1.0, "{line:?}");
    }
}

#[test]
fn every_fold_arrow_stands_in_column_2_x_depth() {
    // what a dragged group's level is read from and drawn at (ghost/level.rs: 2 × level, from column 0)
    let (rows, groups) = (raw(KUNDEN, &TABS, &FOLDED, &TIME, 32), read(KUNDEN));
    let mut seen = 0;
    for line in rows.iter().map(|l| text(l)) {
        if let Some(at) = line.chars().position(|c| c == '▾' || c == '▸') {
            let name: String = line.chars().skip(at + 2).take_while(|c| !c.is_whitespace()).collect();
            assert_eq!(groups.iter().find(|g| g.name == name).map(|g| g.depth), Some(at / 2), "{line}");
            (seen, _) = (seen + 1, assert_eq!(at % 2, 0, "{line}"));
        }
    }
    assert_eq!(seen, 9, "every header of the Guides block"); // Kunden, EDK, ville-fr, Winterthur, Biel, Köniz, New, Bern, St.Gallen
}

#[test]
fn a_bright_tint_goes_halfway_to_white_none_or_black_dim() {
    assert_eq!(colour("#4f4821", 38), "\x1b[38;2;200;182;83m");
    assert_eq!(colour("#ffcc00", 38), "\x1b[38;2;255;229;127m");
    assert!(["", "-", "#000000", "#12"].iter().all(|t| colour(t, 38) == fg("dim")));
}

#[test]
fn narrow_the_name_is_cut_never_the_guides_time_start_button_or_plus() { // depth 2 at width 26
    let (long, conf) = ("Abcdefghijklmnopqrstuvwxyz", KUNDEN.replace("New ", "Abcdefghijklmnopqrstuvwxyz "));
    let list = [("abcdefghijklmnopqrst", long), ("s", "St.Gallen")];
    let rows: Vec<String> = raw(&conf, &list, &[], &[(long, "▶ 2h0m")], 26).iter().map(|l| text(l)).collect();
    assert_eq!(rows[1..4], [format!("├ ▾ Köniz{}▷ + ", " ".repeat(13)), "│ └ ▾ Abcdefghij ▶ 2h0m + ".into(),
                            "│      abcdefghijklmnopqrs".into()]);
    assert_eq!(text(&raw(&conf, &list, &[], &[], 26)[2]), "│ └ ▾ Abcdefghijklmno ▷ + ");
    let groups = read(&conf); // the time's, the ▷'s and the +'s click columns count the guides
    let keep: Vec<bool> = (0..groups.len()).map(|i| i == 7 || i == 11).collect();
    let s = walk(&groups, &keep, &HashSet::new()).into_iter().find(|s| s.group == 7).unwrap();
    let (_, span, plus) = head::row(&groups[7], &s.head, false, 1, Some(("▶ 2h0m".into(), "busy")), 26);
    assert_eq!((span, plus), (Some((18, 23)), Some(25)));
    let (_, span, plus) = head::row(&groups[7], &s.head, false, 1, None, 26);
    assert_eq!((span, plus), (Some((23, 23)), Some(25)));
}
