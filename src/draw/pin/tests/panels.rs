//! The dashboard has several panes (its panels) and is still one pinned row with no count: only a tab row (row.rs) shows `▥`.
use super::plain;
use crate::draw::pin::top;
use crate::model::{tabs, FIELDS};

#[test]
fn a_dashboard_of_several_panels_is_the_glyph_and_the_name_and_no_count() {
    let line = |i: usize| {
        let mut f = vec![String::new(); FIELDS.len()];
        (f[0], f[1], f[2], f[6], f[15], f[19], f[26]) = ("@3".into(), "1".into(), "dashboard".into(), if i == 0 { "1" } else { "0" }.into(), format!("%{i}"), "0".into(), "1".into());
        f.join("\t")
    };
    let d = tabs(&(0..3).map(line).collect::<Vec<_>>()).remove(0);
    assert_eq!(d.panes, 3);
    assert_eq!(plain(&top(&[d], 20).0[1]), format!(" ▦ dashboard{}", " ".repeat(8)));
}
