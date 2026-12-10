//! The claude options a restart is given: the caller's own, with whatever would have picked a
//! conversation for them taken out and `--resume <session>` put in its place, so the chat's own
//! conversation continues rather than theirs (session.rs).
/// The caller's options without their `--continue`, `-c`, `--resume`, `-r` and `--session-id` (with
/// its value: the next option, if it is no flag), and with `--resume <session>` when there is one.
pub fn options(opts: &[String], session: Option<&str>) -> Vec<String> {
    let (mut out, mut it) = (Vec::new(), opts.iter().peekable());
    while let Some(o) = it.next() {
        match o.as_str() {
            "--continue" | "-c" => {}
            "--resume" | "-r" | "--session-id" => drop(it.next_if(|v| !v.starts_with('-'))),
            o if o.starts_with("--resume=") || o.starts_with("--session-id=") => {}
            _ => out.push(o.clone()),
        }
    }
    out.extend(session.into_iter().flat_map(|s| ["--resume".into(), s.into()]));
    out
}
