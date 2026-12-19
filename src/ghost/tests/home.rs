//! ghost.rs and drag/tab.rs: a row without a spot above leaves the ghost where it last stood, at its
//! own place once a newer frame lost that spot's row; the dragged tab's own row gone ends the drag;
//! back at its own place nothing runs, without a move off its row the release goes to the tab; every
//! row shown at the press stays shown.
use super::{cmds, drag, frame, frame_of, text, P, TREE};
use crate::draw::Row;
use crate::frame::Frame;
use crate::drag::{left, Drag};
use crate::ghost::{gone, screen, Spot};
use crate::input::Click;

#[test]
fn no_spot_leaves_the_ghost_where_it_last_stood() {
    // row 19 under 4tw's header (Zug's row gone), then 18: 4tw's header, a blank row above; then the top
    for path in [&[19, 18][..], &[19, 2], &[19, 1]] {
        let (lines, sent) = drag(&frame(&[]), "@8", path);
        assert_eq!((text(&lines[18]), sent), ("   z".into(), cmds("4tw", Some(("-b", "@9")))), "{path:?}");
    }
    assert_eq!(drag(&frame(&[]), "@8", &[1]).1, Vec::<String>::new()); // never a spot: home, nothing
}

#[test]
fn back_home_nothing_a_click_goes_there_rows_shown_at_the_press_stay() {
    let f = frame(&[]);
    for (src, home) in [("@1", 4), ("@2", 5), ("@8", 17)] {
        let (lines, sent) = drag(&f, src, &[home + 2, home]);
        assert!(sent.is_empty(), "{src}: {sent:?}");
        let plain: Vec<String> = f.screen.lines.iter().map(|l| text(l)).collect();
        assert_eq!(lines.iter().map(|l| text(l)).collect::<Vec<_>>(), plain, "{src} drawn at its own place");
        assert_eq!(drag(&f, src, &[home, home]).1, [format!("select-window -t {src}")]); // no move off it
    }
    let (lines, _) = drag(&f, "@3", &[22]); // Winterthur's only tab under Default's header, now row 21
    assert!(lines.iter().any(|l| text(l) == "├ ▾ Winterthur") && text(&lines[21]) == "   w");
    let mut d = Drag { row: 17, col: 5, what: Row::Tab("@8".into()), at: Some(12), x: 5, spot: None };
    assert!(screen(&f, &mut d).is_some() && d.spot == Some(Spot::After("@5".into())));
}

#[test]
fn a_spot_whose_row_went_since_falls_back_home() {
    let at = |spot: Spot| Drag { row: 17, col: 5, what: Row::Tab("@8".into()), at: Some(1), x: 5, spot: Some(spot) };
    // after Köniz's ~, then Köniz folded (no ~ row) and the pointer on the top row: Zug's first, as it was
    let (f, mut d) = (frame(&["Köniz"]), at(Spot::After("@5".into())));
    let lines = screen(&f, &mut d).map(|s| s.0).unwrap_or_default();
    assert_eq!(d.spot, Some(Spot::First("Zug".into())));
    let plain: Vec<String> = f.screen.lines.iter().map(|l| text(l)).collect();
    assert_eq!(lines.iter().map(|l| text(l)).collect::<Vec<_>>(), plain, "drawn at its own place");
    let up = Click { right: false, release: true, motion: false, col: 5, row: 1, with_in: false };
    assert!(left(&up, f.screen.rows.get(1), &f.tabs, &f.groups, &f.folded, &P, &mut Some(d)).is_empty());
    // first in Biel, then Biel folded: its header shows, the spot does not
    let mut d = at(Spot::First("Biel".into()));
    assert!(screen(&frame(&["Biel"]), &mut d).is_some() && d.spot == Some(Spot::First("Zug".into())));
}

#[test]
fn the_dragged_tab_s_own_row_gone_ends_the_drag() {
    let held = |f: &Frame, d: &Drag| f.held && !gone(f, d); // what turn.rs keeps a drag on
    let zug = || Drag { row: 17, col: 5, what: Row::Tab("@8".into()), at: Some(12), x: 5, spot: None };
    assert!(held(&frame(&[]), &zug()), "Zug's row is drawn: held");
    // Zug's group folded away under Kunden: no row of its own anywhere, so no ghost can show
    let folded = frame(&["Kunden"]);
    assert!(gone(&folded, &zug()) && !held(&folded, &zug()));
    assert!(screen(&frame(&["Kunden"]), &mut zug()).is_none(), "and nothing to draw");
    // a tab drawn twice keeps both rows in reach: one of them gone is not this
    let twice = frame_of(&format!("{TREE}Default - -\n"), &[]);
    let h = Drag { row: 20, col: 5, what: Row::Tab("@10".into()), at: Some(3), x: 5, spot: None };
    assert!(!gone(&twice, &h) && held(&twice, &h));
    assert!(!gone(&frame(&[]), &Drag { row: 2, col: 5, what: Row::Group("EDK".into(), None, None), at: Some(4), x: 5, spot: None }),
            "a group drag is not a tab's");
}
