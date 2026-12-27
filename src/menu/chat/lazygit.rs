//! menu/chat/lazygit.rs: whether `lazygit` is on PATH, for the chat's `Review` entry (spec chat-gate, story 6): asked of the file system at most once a minute, and
//! only while some tab carries a mark (a menu with no marked tab never asks), never once a frame; between two asks the answer stands, so a lazygit installed or removed shows
//! within a minute.
use crate::settings::env::find_on;
use std::time::{Duration, Instant};

const KEEP: Duration = Duration::from_secs(60);

pub struct Lazygit {
    look: Box<dyn Fn() -> bool>,
    kept: Option<(Instant, bool)>, // when it was asked and what came back
}

impl Lazygit {
    pub fn new() -> Lazygit {
        Lazygit::on_path(std::env::var("PATH").unwrap_or_default())
    }

    /// Looking for `lazygit` in the folders of a PATH text.
    fn on_path(path: String) -> Lazygit {
        Lazygit::with(Box::new(move || find_on("lazygit", &path)))
    }

    pub(super) fn with(look: Box<dyn Fn() -> bool>) -> Lazygit {
        Lazygit { look, kept: None }
    }

    /// Is lazygit on PATH at `now`: the kept answer while it is under a minute old, else a fresh ask.
    pub fn on(&mut self, now: Instant) -> bool {
        match self.kept {
            Some((at, on)) if now.saturating_duration_since(at) < KEEP => on,
            _ => {
                let on = (self.look)();
                self.kept = Some((now, on));
                on
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, fs, os::unix::fs::PermissionsExt, rc::Rc};

    #[test]
    fn the_look_goes_by_the_name_lazygit_in_the_folders_of_the_path_text() {
        let dir = std::env::temp_dir().join(format!("tabrail-lazygit-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let (none, path) = (std::env::temp_dir().join("tabrail-no-such-folder-for-lazygit"), dir.display().to_string());
        let on = |text: String| Lazygit::on_path(text).on(Instant::now());
        assert!(!on(format!("{}:{path}", none.display())) && !on(String::new()), "nothing there, or no folders at all");
        fs::write(dir.join("lazygit"), "#!/bin/sh\n").unwrap();
        assert!(!on(path.clone()), "a file with no execute bit is no program");
        fs::set_permissions(dir.join("lazygit"), fs::Permissions::from_mode(0o755)).unwrap();
        assert!(on(format!("{}:{path}", none.display())) && on(path.clone()), "an executable one in any folder of the text");
        fs::rename(dir.join("lazygit"), dir.join("lazygit2")).unwrap();
        assert!(!on(path), "another name is not lazygit");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_file_system_is_asked_once_a_minute_however_many_frames_come() {
        let asks = Rc::new(Cell::new(0));
        let answer = Rc::new(Cell::new(true));
        let (a, r) = (asks.clone(), answer.clone());
        let mut lazygit = Lazygit::with(Box::new(move || { a.set(a.get() + 1); r.get() }));
        let t0 = Instant::now();
        let seen: Vec<bool> = (0..40).map(|i| lazygit.on(t0 + Duration::from_millis(i * 1000 / 4))).collect(); // forty frames in ten seconds
        assert_eq!((asks.get(), seen.iter().all(|&on| on)), (1, true));
        answer.set(false);
        assert!(lazygit.on(t0 + Duration::from_secs(59)) && asks.get() == 1, "the kept answer stands under a minute");
        assert!(!lazygit.on(t0 + Duration::from_secs(60)) && asks.get() == 2, "and a fresh ask after it");
        assert!(!lazygit.on(t0 + Duration::from_secs(61)) && !lazygit.on(t0 + Duration::from_secs(119)) && asks.get() == 2);
        answer.set(true);
        assert!(lazygit.on(t0 + Duration::from_secs(120)) && asks.get() == 3);
    }
}
