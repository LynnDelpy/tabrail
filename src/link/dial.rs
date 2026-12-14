//! Finding the hub (hub.rs) and listening to it, for link.rs.
use crate::control::Event;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant, UNIX_EPOCH};
use std::{env, fs, path::{Path, PathBuf}, process, thread};

/// The folder of tabrail's runtime files, where menu.rs has its own, private to this user: one that is
/// anyone else's or a link (a shared /tmp can hold a planted one) is not used, and a loose one of ours
/// is closed. Any user who could get into it could stand in for a hub, to whom the sidebars send their
/// commands and from whom they take their rows.
fn private_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into())).join("tabrail");
    let _ = fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir);
    let (found, me) = (fs::symlink_metadata(&dir).ok()?, fs::metadata("/proc/self").ok()?);
    if !found.is_dir() || found.uid() != me.uid() {
        return None;
    }
    if found.mode() & 0o077 != 0 {
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).ok()?;
    }
    Some(dir)
}

/// The hub's socket: the tmux server's pid in the name (session ids repeat across servers) and this
/// build of the binary, so that a rebuilt tabrail does not meet an older hub.
pub fn sock(server: &str, session: &str) -> Option<PathBuf> {
    let build = fs::metadata("/proc/self/exe").and_then(|m| m.modified()).ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Some(private_dir()?.join(format!("{server}-hub-{}-{build:x}.sock", session.trim_start_matches('$'))))
}

/// Dial the hub for `secs` seconds, starting one (detached, `setsid -f`: the pane closing must not end
/// it for the other sidebars) every second it does not answer. A hub that finds another running ends.
pub fn dial(sock: &Path, session: &str, secs: u64) -> Option<UnixStream> {
    let (end, mut started) = (Instant::now() + Duration::from_secs(secs), None::<Instant>);
    while Instant::now() < end {
        if let Ok(stream) = UnixStream::connect(sock) {
            return Some(stream);
        }
        if started.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            started = Some(Instant::now());
            let exe = format!("/proc/{}/exe", process::id()); // this build, even if its file was replaced
            let _ = Command::new("setsid").args(["-f", &exe, "--hub", session]).arg(sock)
                .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        }
        thread::sleep(Duration::from_millis(30));
    }
    None
}

/// What the hub says until the line ends: `n LINE` a notification, `r LINE`… `e` a reply, `x` tmux is
/// gone. True for that (or nobody listening); false if the hub was lost.
pub fn pump(stream: UnixStream, events: &Sender<Event>) -> bool {
    let mut reply = Vec::new();
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        let text = line.get(2..).unwrap_or("").to_string();
        let sent = match line.as_bytes().first() {
            Some(b'n') => events.send(Event::Note(text)),
            Some(b'r') => Ok(reply.push(text)),
            Some(b'e') => events.send(Event::Reply(std::mem::take(&mut reply))),
            Some(b'x') => return true,
            _ => Ok(()),
        };
        if sent.is_err() {
            return true;
        }
    }
    false
}

pub fn tmux_alive() -> bool {
    Command::new("tmux").args(["display", "-p", ""]).stdout(Stdio::null()).stderr(Stdio::null())
        .status().is_ok_and(|s| s.success())
}
