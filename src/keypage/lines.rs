//! The page's text: the rows of the list file and the lines they make.

pub struct Row<'a> {
    pub group: &'a str,
    pub key: &'a str,
    pub what: &'a str,
}

/// The rows of `text`: five fields (where, group, key, ref, what) with a TAB between them; a comment (`#`), a blank line and a line of
/// another shape are no rows (the test of the file says which, by line).
pub fn parse(text: &str) -> Vec<Row<'_>> {
    text.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        (f.len() == 5 && !f[1].is_empty() && !f[2].is_empty()).then(|| Row { group: f[1], key: f[2], what: f[4] })
    }).collect()
}

/// The one line of a page with no rows: the file could not be read (`read` false) or holds no row.
pub fn none(path: &str, read: bool, width: usize) -> Vec<String> {
    vec![format!(" {} {path}", if read { "no rows in" } else { "no list:" }).chars().take(width).collect()]
}

/// The lines of the groups in the order they first appear, none longer than `width` characters (a group's name in bold, its rows with the
/// keys in one column), a blank line between two groups.
pub fn body(rows: &[Row], width: usize) -> Vec<String> {
    let kw = rows.iter().map(|r| r.key.chars().count()).max().unwrap_or(0).min(26);
    let fit = |s: String| s.chars().take(width).collect::<String>();
    let mut groups: Vec<&str> = Vec::new();
    for r in rows {
        if !groups.contains(&r.group) {
            groups.push(r.group);
        }
    }
    let mut out = Vec::new();
    for g in groups {
        if !out.is_empty() {
            out.push(String::new());
        }
        out.push(format!("\x1b[1m{}\x1b[0m", fit(format!(" {g}"))));
        out.extend(rows.iter().filter(|r| r.group == g).map(|r| fit(format!("   {:<kw$}  {}", r.key, r.what))));
    }
    out
}
