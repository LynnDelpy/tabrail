//! agents/rows.rs: the chat's mark in front of the row (look/class.rs): a refused push on a chat that is not waiting, and `shapes`.
use super::super::{line, list, screen, widths};
use super::wait::{plain, tab};

#[test]
fn a_refused_push_on_an_idle_or_working_chat_reads_needs_you_in_its_own_tier() {
    let (idle, busy) = (tab(1, "idle", "idle", "2;/r"), tab(2, "busy", "thinking", "merge;/r"));
    let (plain_idle, plain_busy) = (tab(3, "i2", "idle", ""), tab(4, "b2", "thinking", ""));
    let rows = list(&[idle, busy, plain_idle, plain_busy], 1000);
    let names: Vec<&str> = rows.iter().map(|e| e.topic.as_str()).collect();
    assert_eq!(names, ["busy", "b2", "idle", "i2"], "the order is the tiers' (working, then idle), the mark leaves it alone");
    let w = widths(&rows, 60);
    let red = "\x1b[38;2;243;139;168m●";
    assert_eq!(rows.iter().map(|e| line(e, false, w, 59, false).contains(red) && !e.note.is_empty()).collect::<Vec<_>>(), [true, false, true, false]);
    assert_eq!(plain(line(&rows[0], false, w, 59, false)).chars().take(4).collect::<String>(), "  ● ");
    assert!(line(&rows[1], false, w, 59, false).contains("\x1b[38;2;249;226;175m●") && line(&rows[3], false, w, 59, false).contains("\x1b[38;2;108;112;134m●"));
}

#[test]
fn shapes_draw_a_glyph_per_class_in_the_same_columns_as_the_dots() {
    let rows = list(&[tab(1, "w", "waiting", ""), tab(2, "f", "failed", ""), tab(3, "b", "writing", ""), tab(4, "d", "done", ""), tab(5, "i", "idle", "")], 1000);
    let w = widths(&rows, 40);
    let (dots, shapes): (Vec<String>, Vec<String>) = rows.iter().map(|e| (plain(line(e, false, w, 39, false)), plain(line(e, false, w, 39, true)))).unzip();
    assert_eq!(shapes.iter().map(|l| l.chars().nth(2).unwrap()).collect::<String>(), "◆✗○▶○", "in the tiers' order: done reads idle where nothing set @finished");
    assert!(dots.iter().all(|l| l.starts_with("  ● ")) && dots.iter().zip(&shapes).all(|(a, b)| a.chars().count() == b.chars().count() && a.chars().skip(4).eq(b.chars().skip(4))));
    assert_eq!(screen(&rows, (0, 0, false), (40, 6), true).iter().map(|l| plain(l.clone()).chars().nth(2).unwrap_or(' ')).collect::<String>(), "◆✗○▶○ ".to_string());
}
