//! menu/chat/origins/git.rs: the lookup itself, on the thread of a batch.
use std::process::{Command, Stdio};

/// The origin URL of the repo at `path` as `git remote get-url origin` prints it: `Ok(None)` for no repo or no origin, `Err` where git gave no answer (it did not start,
/// or `timeout` let it go after 2 seconds), which is not the same: an answer already kept stays.
pub fn get(path: &str) -> Result<Option<String>, ()> {
    let out = Command::new("timeout").args(["2", "git", "-C", path, "remote", "get-url", "origin"]).stdin(Stdio::null()).stderr(Stdio::null()).output().map_err(|_| ())?;
    match out.status.code() {
        Some(0) => Ok(String::from_utf8(out.stdout).ok().map(|s| s.trim_end_matches('\n').to_string()).filter(|s| !s.is_empty())),
        Some(124 | 137) | None => Err(()), // timeout's own codes (time up, git had to be killed), or a signal
        Some(_) => Ok(None),              // git's: not a repo (128), no such remote (2)
    }
}
