//! draw.rs's tree: the groups that show, in order, and the guides before their rows. A group shows
//! while it or one below it holds a tab or has a timer, unless a folded group above hides it. Two
//! columns per level: a group's fold arrow at column 2 × depth, its ├ (└ on its parent's last shown
//! subgroup) under its parent's arrow; an ancestor's column │ while that ancestor has a shown subgroup
//! further down, and a group's own tab rows │ under its arrow while shown subgroups follow them; else
//! blank. Each guide in the tint, brightened, of the group whose subgroups it connects, on the
//! sidebar's background: a top-level group without subgroups and its tabs have none.
use crate::draw::{hex, rgb};
use crate::groups::{parent, subtree, Group};
use std::collections::HashSet;

/// What a row draws before its own text (head.rs, row.rs): `text` up to its last guide, `cols`
/// columns with the blanks between guides, then `pad` blank columns.
#[derive(Debug, Default, PartialEq)]
pub struct Lead {
    pub text: String,
    pub cols: usize,
    pub pad: usize,
}

/// A group that shows: its index in the groups, its header's lead and its tab rows'.
pub struct Shown {
    pub group: usize,
    pub head: Lead,
    pub tabs: Lead,
}

/// The groups that show, in order; `keep[i]`: group `i` itself holds a tab or has a timer.
pub fn walk(groups: &[Group], keep: &[bool], folded: &HashSet<String>) -> Vec<Shown> {
    let (mut order, mut i) = (Vec::new(), 0);
    while i < groups.len() {
        let end = subtree(groups, i).end;
        let show = keep[i..end].contains(&true);
        if show {
            order.push(i);
        }
        i = if show && !folded.contains(&groups[i].name) { i + 1 } else { end };
    }
    // the first group shown after a group's tree is its next shown sibling, if it is as deep
    let mut last = vec![true; groups.len()];
    for (p, &i) in order.iter().enumerate() {
        let end = subtree(groups, i).end;
        last[i] = !order[p + 1..].iter().find(|&&j| j >= end).is_some_and(|&j| groups[j].depth == groups[i].depth);
    }
    order.iter().enumerate().map(|(p, &i)| {
        let below = order.get(p + 1).is_some_and(|&j| j < subtree(groups, i).end); // a shown subgroup
        let mut path = vec![i]; // its ancestors from the top, then itself
        while let Some(up) = parent(groups, path[0]) {
            path.insert(0, up);
        }
        // per level above: the guide in that ancestor's column and the group whose colour it has
        let mut guides: Vec<_> = path.windows(2).map(|w| (!last[w[1]]).then_some(('│', w[0]))).collect();
        let depth = guides.len();
        let tabs = lead(groups, &[&guides[..], &[below.then_some(('│', i))]].concat(), 2 * depth + 1);
        if let Some(own) = guides.last_mut() {
            *own = Some((if last[i] { '└' } else { '├' }, path[depth - 1]));
        }
        Shown { group: i, head: lead(groups, &guides, 2 * depth), tabs }
    }).collect()
}

/// `guides` drawn one per two columns, `cols` columns in all.
fn lead(groups: &[Group], guides: &[Option<(char, usize)>], cols: usize) -> Lead {
    let mut lead = Lead::default();
    for (k, guide) in guides.iter().enumerate() {
        if let Some((c, g)) = guide {
            lead.text += &format!("{}{}{c}", " ".repeat(2 * k - lead.cols), colour(&groups[*g].tint, 38));
            lead.cols = 2 * k + 1;
        }
    }
    lead.pad = cols - lead.cols;
    lead
}

/// A guide's colour as layer `layer` of an SGR escape (38 the guides, 48 a lit header's band, head.rs):
/// `tint` (#rrggbb) brightened with its hue kept, scaled until its brightest channel is 200 (one at 200
/// or brighter halfway to white); dim for a group without a tint, or a black one.
pub(crate) fn colour(tint: &str, layer: u8) -> String {
    let c = |i: usize| tint.strip_prefix('#')?.get(i..i + 2).and_then(|h| u32::from_str_radix(h, 16).ok());
    let (Some(r), Some(g), Some(b)) = (c(0), c(2), c(4)) else { return rgb(layer, &hex("dim")) };
    let max = r.max(g).max(b);
    let up = |v: u32| if max < 200 { v * 200 / max } else { v + (255 - v) / 2 };
    rgb(layer, &if max == 0 { hex("dim") } else { format!("{:02x}{:02x}{:02x}", up(r), up(g), up(b)) })
}

#[cfg(test)]
mod tests;
