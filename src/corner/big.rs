//! The Grown block: the whole open list, the selected item marked ❯, its origin and detail under it
//! while the detail is open, and the keys, or the one-line field, on the last row. Taller than half its
//! window it scrolls with the selection. The grown width is all it may take (cap), not what its rows
//! need, so moving the selection never resizes the pane.
use super::block::{head, len, pad, tones, OFF};
use super::state::{Size, State};

pub const KEYROW: &str = "  + a add  e edit  x done  d delete  1 2 3 level  esc";

fn cut(s: &str, n: usize) -> String {
    if len(s) > n { format!("{}…", head(s, n.saturating_sub(1))) } else { s.to_string() }
}

/// The rows, and the item each holds (its number, `-` for a detail row, `+` for the keys row); the
/// offset it scrolled to goes into `st.top`.
pub fn grown(st: &mut State, w: usize, win_rows: usize) -> (Vec<String>, Vec<String>) {
    let rows = (win_rows / 2).max(3);
    let dt = st.size == Size::Detail;
    let (mut foot, mut fld) = (KEYROW.to_string(), false);
    if st.field.is_some() { (foot, fld) = (st.txt.clone(), true); }
    if !st.msg.is_empty() { (foot, fld) = (st.msg.clone(), false); }
    let (mut menu, mut out, mut at, (dim, tagc, high)) = (Vec::new(), Vec::new(), 0, tones());
    for (n, it) in st.items.iter().enumerate() {
        let mark = match it.level.as_str() { "high" => format!("{high}!{OFF}"), "low" => format!("{dim}↓{OFF}"), _ => " ".into() };
        let tag = head(&it.tag, w.saturating_sub(4));
        let room = w as i64 - 5 - len(&tag) as i64;
        let txt = if room < 1 { String::new() } else { cut(it.text(), room as usize) };
        let fill = pad(w as i64 - 4 - len(&txt) as i64 - len(&tag) as i64);
        let pointer = if n + 1 == st.idx { "❯ " } else { "  " };
        menu.push((n + 1).to_string());
        out.push(format!("{pointer}{mark} {dim}{txt}{fill}{tagc}{tag}{OFF}"));
        if n + 1 == st.idx {
            at = out.len();
            if dt {
                for d in &st.det { menu.push("-".into()); out.push(format!("{dim}      {}{OFF}", cut(d, w.saturating_sub(6)))); }
            }
        }
    }
    if dt && at == 0 {
        for _ in 0..2 { menu.push("-".into()); out.push(String::new()); }   // counted, or the pane is two rows short
    }
    let (k, avail, dt2) = (out.len() as i64, rows as i64 - 1, i64::from(dt) * 2);
    let (at, mut top) = (at as i64, st.top as i64);
    if k <= avail { top = 1; } else {   // scrolled as little as the selection allows
        if top < 1 || top > k { top = 1; }
        top = top.min(at);
        if at + dt2 > top + avail - 1 { top = at + dt2 - avail + 1; }
        top = top.min(k - avail + 1).max(1);
    }
    st.top = top as usize;
    let end = (top + avail).min(k + 1);
    let (mut shown, mut ids) = (out[top as usize - 1..end as usize - 1].to_vec(), menu[top as usize - 1..end as usize - 1].to_vec());
    ids.push("+".into());
    shown.push(if !fld { format!("{dim}{}{OFF}", cut(&foot, w)) } else {
        let tail: String = if len(&foot) > w.saturating_sub(3) { foot.chars().skip(len(&foot) + 3 - w).collect() } else { foot };
        format!("  {tail}▌")
    });
    (shown, ids)
}

#[cfg(test)]
mod tests;
