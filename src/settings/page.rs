//! What the settings page shows, as lines of at most `width` characters: the rows (the selected one marked `>` and in reverse), the options
//! of tmux.conf read only, the line that the gate is no security boundary, what the selected row lacks and the keys.
use super::{rows::{self, Kind, ROWS}, Page};

pub fn lines(p: &Page, width: usize) -> Vec<String> {
    let fit = |s: String| s.chars().take(width).collect::<String>();
    let mut out = vec![fit(" tabrail settings".into()), String::new()];
    for (i, row) in ROWS.iter().enumerate() {
        let (need, now) = (rows::missing(row, &p.env), rows::value(&p.file, row));
        let lack = rows::lacks(row, &p.env, now);
        let (state, mut note) = match row.kind {
            Kind::Feature if !need.is_empty() => ("off", need.iter().map(|n| n.0.as_str()).collect::<Vec<_>>().join(", ")),
            _ if !lack.is_empty() => (now, lack[0].0.clone()),
            _ => (now, row.note.to_string()),
        };
        if let (Some(why), true) = (&p.failed, i == p.at) {
            note = format!("write failed: {why}");
        }
        let text = fit(format!("{} {:<17} {:<8} {note}", if i == p.at { '>' } else { ' ' }, row.label, state));
        out.push(if i == p.at { format!("\x1b[7m{text:<width$}\x1b[0m") } else { text.trim_end().to_string() });
    }
    out.extend([String::new(), fit(" Commands of tmux.conf (read only):".into())]);
    for (name, value) in &p.env.options {
        out.push(fit(format!("   {name:<19} {}", value.as_deref().unwrap_or("not set"))));
    }
    out.extend([String::new(), fit(" The gate is not a security boundary: git push --no-verify, gh api,".into()),
                fit(" an MCP tool or changing this setting get past it.".into())]);
    let at = &ROWS[p.at];
    out.extend(rows::missing(at, &p.env).into_iter().chain(rows::lacks(at, &p.env, rows::value(&p.file, at))).map(|(_, fix)| fit(format!(" To fix: {fix}"))));
    out.push(fit(" j/k move   Enter or Space switch   q or Esc close".into()));
    out
}
