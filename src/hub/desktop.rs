//! The desktop's notification: one `notify-send` process, started with its arguments one by one (no shell, no wrapper), which the hub never waits for: a thread of its own
//! looks every 50 ms whether it has ended and kills it at its limit (8 s; `TABRAIL_NOTIFY_WAIT`, 1 to 8, shortens it for a test). A machine without `notify-send` starts nothing.
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::sync::{Arc, Mutex};
use std::{env, thread};

const LONGEST: u64 = 8;

/// The limit from `TABRAIL_NOTIFY_WAIT`'s text.
pub fn limit(v: Option<&str>) -> Duration {
    Duration::from_secs(v.and_then(|s| s.parse().ok()).filter(|n| (1..=LONGEST).contains(n)).unwrap_or(LONGEST))
}

fn watch(mut child: Child, limit: Duration) {
    let end = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(None) if Instant::now() < end => thread::sleep(Duration::from_millis(50)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
            Ok(Some(_)) => return,
            Err(_) => {
                let _ = child.kill(); // a child that cannot be asked about is not left to run on
                let _ = child.wait();
                return;
            }
        }
    }
}

/// `program` started with the notification `body` under the title `tabrail`, none where there is no such program.
fn start(program: &str, body: &str) -> Option<Child> {
    Command::new(program).args(["-a", "tabrail", "--", "tabrail", body]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()
}

/// The notification `body`: one `notify-send`, or nothing on a machine without it. A watcher that cannot be started kills and reaps it at once. A hub that ends first leaves a
/// notify-send that is running to end by itself (README, Not seen).
pub fn send(body: &str) {
    let Some(child) = start("notify-send", body) else { return };
    let limit = limit(env::var("TABRAIL_NOTIFY_WAIT").ok().as_deref());
    let slot = Arc::new(Mutex::new(Some(child)));
    let mine = slot.clone();
    let started = thread::Builder::new().stack_size(64 * 1024).spawn(move || {
        let child = mine.lock().ok().and_then(|mut g| g.take());
        child.into_iter().for_each(|c| watch(c, limit));
    });
    if started.is_err() {
        if let Some(mut c) = slot.lock().ok().and_then(|mut g| g.take()) {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

#[cfg(test)]
mod tests;
