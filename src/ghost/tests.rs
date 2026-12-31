//! ghost.rs and drag/tab.rs: the story's matrix on screens draw.rs builds (Kunden's tree, a tab in
//! each group but Kunden, width 32): where the ghost shows while Zug's tab is dragged, the header lit,
//! and what the release sends; no spot, back home and a click: home.rs; within one group, the lit
//! header's text, never after itself: order.rs.
use super::screen;
use crate::drag::{left, Drag};
use crate::frame::Frame;
use crate::{draw, draw::{view::Scroll, Row}, groups::read, head, input::Click, menu::Place, model, timer::Timers};

const TREE: &str = "Kunden #4f4821 ✚\n  EDK #5e3f53 ✚\n  Winterthur #415960 ✚\n  Biel #604b49 ✚\n  Köniz #402f42 ✚\n    \
                    New #2f364f ✚\n    Bern #3e4b6b ✚\n  Zug #3a344e ✚\n4tw #2a383b ●\n";
const TABS: [(&str, &str); 10] = [("e1", "EDK"), ("e2", "EDK"), ("w", "Winterthur"), ("b", "Biel"), ("~", "Köniz"),
                                  ("n", "New"), ("r", "Bern"), ("z", "Zug"), ("t", "4tw"), ("h", "Default")];
const P: Place = Place { pane: "%1", helper: "", mover: "", nester: "", namer: "", timer: "", colourer: "", grouper: "" };
const REFRESH: &str = "set-buffer -b sidebar-refresh x";

/// The frame with TABS as @1 … @10 in that window order, the `folded` groups.
fn frame(folded: &[&str]) -> Frame {
    frame_of(TREE, folded)
}

/// The same with the groups file `tree`.
fn frame_of(tree: &str, folded: &[&str]) -> Frame {
    let tabs: Vec<_> = TABS.iter().enumerate().map(|(i, (name, group))| {
        let mut f = vec![String::new(); model::FIELDS.len()];
        (f[0], f[2], f[4], f[19]) = (format!("@{}", i + 1), name.to_string(), group.to_string(), "0".into());
        model::tabs(&[f.join("\t")]).remove(0)
    }).collect();
    let (groups, folded) = (read(tree), folded.iter().map(|s| s.to_string()).collect());
    let screen = draw::screen(&tabs, &groups, &folded, &Timers::parse(""), "", (32, 30), 0, Scroll::default());
    Frame { tabs, groups, folded, screen, size: (32, 30), now: 0, timers: Timers::parse(""), held: true }
}

/// `line` as it shows, a header's ▷ and + and the blanks at the right end left out.
fn text(line: &str) -> String {
    let mut esc = false; // from \x1b to its m
    let out: String = line.chars().filter(|&c| (!esc && c != '\x1b', esc = (esc || c == '\x1b') && c != 'm').0).collect();
    out.trim_end_matches([' ', '+', head::START.chars().next().unwrap_or(' ')]).into()
}

/// Tab `src` pressed on its row, moved over the rows `path` (drawn after each), let go on the last:
/// the lines last drawn, as turn.rs draws and lets go, and the commands the release sends.
fn drag(f: &Frame, src: &str, path: &[usize]) -> (Vec<String>, Vec<String>) {
    let from = f.screen.rows.iter().position(|r| matches!(r, Row::Tab(id) if id == src)).unwrap();
    let mut d = Some(Drag { row: from, col: 5, what: Row::Tab(src.into()), at: None, x: 5, spot: None });
    let mut lines = f.screen.lines.clone();
    for &y in path {
        d.as_mut().unwrap().to(y, 5);
        lines = screen(f, d.as_mut().unwrap()).map_or(f.screen.lines.clone(), |s| s.0);
    }
    let up = *path.last().unwrap_or(&from);
    super::place(f, d.as_mut().unwrap()); // the release's row
    let click = Click { right: false, release: true, motion: false, col: 5, row: up, with_in: false };
    let sent = left(&click, f.screen.rows.get(up), &f.tabs, &f.groups, &f.folded, &P, &mut d);
    assert!(d.is_none(), "the release ends the drag");
    (lines, sent)
}

fn cmds(group: &str, mv: Option<(&str, &str)>) -> Vec<String> {
    let mut c = vec![format!("set -w -t @8 @group '{group}'")];
    if let Some((side, to)) = mv {
        c.extend([format!("move-window {side} -s @8 -t {to}"), "move-window -r -t @8".into()]);
    }
    c.push(REFRESH.into());
    c
}

#[test]
fn into_after_a_tab_with_its_group_s_guides_and_header_lit() {
    let f = frame(&[]);
    assert_eq!(text(&f.screen.lines[16]), "     z"); // Zug's tab on row 17, Köniz's ~ on row 11
    let (lines, sent) = drag(&f, "@8", &[15, 12]);
    let rows: Vec<String> = lines[9..18].iter().map(|l| text(l)).collect();
    assert_eq!(rows, ["├ ▾ Köniz", "│ │  ~", "│ │  z", "│ ├ ▾ New", "│ │    n", "│ └ ▾ Bern", "│      r", "└ ▾ Zug", ""]);
    let (ghost, koniz) = (&lines[11], &lines[9]);
    assert_eq!(text(&ghost[..ghost.find("\x1b[7m").unwrap()]), "│ │", "reverse video after the guides: {ghost:?}");
    assert!(koniz.contains("\x1b[48;2;193;142;200m") && !koniz.contains("48;2;64;47;66"), "lit: {koniz:?}");
    assert_eq!(lines.len(), 30);
    assert_eq!(sent, cmds("Köniz", Some(("-a", "@5"))));
}

#[test]
fn under_a_header_first_in_it_folded_last_without_tabs_its_name_only() {
    let (lines, sent) = drag(&frame(&[]), "@8", &[4]); // under EDK's header
    assert_eq!((text(&lines[3]), sent), ("│    z".into(), cmds("EDK", Some(("-b", "@1")))));
    let f = frame(&["Biel"]); // ├ ▸ Biel  1 tab on row 8: last in Biel, its count as it was
    let (lines, sent) = drag(&f, "@8", &[9]);
    assert_eq!([text(&lines[7]), text(&lines[8])], ["├ ▸ Biel  1 tab", "│    z"]);
    assert_eq!(sent, cmds("Biel", Some(("-a", "@4"))));
    let (lines, sent) = drag(&frame(&[]), "@8", &[3]); // under Kunden's header: it has no tab of its own
    assert_eq!((text(&lines[2]), sent), ("│  z".into(), cmds("Kunden", None)));
    let (lines, sent) = drag(&frame(&[]), "@8", &[22]); // under Default's, Zug's row gone: row 21
    assert_eq!((text(&lines[21]), sent), ("   z".into(), cmds("Default", Some(("-b", "@10")))));
    assert!(lines[20].starts_with("\x1b[48;2;108;112;134m"), "no tint: lit dim {:?}", lines[20]);
}

mod attention; mod home; mod order; mod pinned; mod scrolled; mod tree;
