//! The hub: the one process per tmux session (and build of tabrail) that holds the session's control
//! connection, `tmux -C attach-session`, instead of one per sidebar. A sidebar dials its socket
//! (link.rs) and sends lines: `H PANE WINDOW` (who it is), `S 1|0` (takes every notification, or only
//! what route.rs lets a hidden one have) and `C COMMAND` (one tmux command). The hub answers a command
//! with `r LINE` lines and `e`, passes notifications on as `n LINE` and says `x` when tmux is gone. It
//! ends three seconds after its last sidebar left; a second hub of the same socket ends at once (a lock
//! on a file beside it, which the kernel lets go of with its holder).
pub(crate) mod chats;
mod desktop;
mod flood;
pub(crate) mod notify;
mod osc;
mod out;
mod pane;
mod side;
mod state;
mod watch;

use state::State;
use watch::Watch;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc, Mutex, MutexGuard};
use std::{fs, path::Path, thread, time::Duration};

type Shared = Arc<Mutex<State>>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn run(session: &str, sock: &Path) {
    let Ok(holder) = fs::File::create(sock.with_extension("lock")) else { return };
    if holder.try_lock().is_err() {
        return;
    }
    let _ = fs::remove_file(sock);
    let Ok(listener) = UnixListener::bind(sock) else { return };
    let _ = fs::set_permissions(sock, fs::Permissions::from_mode(0o600));
    // Named `tabrail-hub-tmux`: tmux-continuum restores after a reboot only if it finds no other process of the user whose command
    // starts with `tmux` besides the server (`ps -o command | grep ^tmux`), and this client is one. It is still the tmux executable.
    let child = Command::new("tmux").arg0("tabrail-hub-tmux").args(["-C", "attach-session", "-f", "ignore-size", "-t", session])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let Ok((stdin, stdout)) = child.map(|mut c| (c.stdin.take(), c.stdout.take())) else { return };
    let (Some(stdin), Some(stdout)) = (stdin, stdout) else { return };
    let state: Shared = Arc::new(Mutex::new(State::new(stdin)));
    lock(&state).own(&chats::subscribe()); // a tmux that refuses it (before 3.2) leaves a hub that never notifies
    let (tx, rx) = mpsc::channel();
    let watch = Arc::new(Mutex::new(Watch::from_env(std::env::var("TABRAIL_FLOOD_WAIT").ok().as_deref())));
    thread::spawn(move || out::read(stdout, tx, watch));
    let (s, path, session) = (state.clone(), sock.to_path_buf(), session.to_string());
    thread::spawn(move || side::run(rx, &s, &path, &session));
    for stream in listener.incoming().flatten() {
        let s = state.clone();
        let path = sock.to_path_buf();
        let _ = thread::Builder::new().stack_size(128 * 1024).spawn(move || serve(stream, &s, &path));
    }
}

fn leave(sock: &Path) -> ! {
    let _ = fs::remove_file(sock);
    let _ = fs::remove_file(sock.with_extension("lock"));
    std::process::exit(0)
}

/// One sidebar's lines until it hangs up.
fn serve(stream: UnixStream, state: &Shared, sock: &Path) {
    let Ok(out) = stream.try_clone() else { return };
    let _ = out.set_write_timeout(Some(Duration::from_secs(2)));
    let id = lock(state).join(out);
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        let mut st = lock(state);
        match line.split_once(' ') {
            Some(("C", cmd)) => st.command(id, cmd),
            Some(("S", on)) => st.view(id).iter_mut().for_each(|v| v.shown = on == "1"),
            Some(("H", ids)) => st.view(id).iter_mut().for_each(|v| v.window = ids.split(' ').nth(1).unwrap_or("").into()),
            _ => {}
        }
    }
    if lock(state).leave(id) {
        thread::sleep(Duration::from_secs(3));
        if lock(state).is_empty() {
            leave(sock);
        }
    }
}
