//! menu/chat/origins.rs: where each Claude's repo is, for the chat gate's `default (X)` (menu/chat.rs): `git remote get-url origin` in the chat pane's directory, as
//! `tabrail-gate` names a project. A frame never waits for it: `get` answers from what is kept (the last answer, however old, or none yet) and notes a path with no
//! answer, or one over a minute old, as due; `start`, at the end of the frame, looks the due paths up, one after the other, in a thread and sends the answers back, and the
//! sidebar's own loop a note if any is new or changed (a frame that rewrites the menu files: nothing asks tmux, and the other sidebars have answers of their own). An
//! answer of none (no repo, no origin) is an answer too: kept, and not asked for again for a minute; a git that gives none in 2 seconds leaves what was kept (nothing, at first: `default` stays plain).
use crate::control::Event;
use std::{collections::{HashMap, HashSet}, sync::{mpsc::{channel, Receiver, Sender}, Arc}, thread, time::{Duration, Instant}};

mod git;

const KEEP: Duration = Duration::from_secs(60);
pub const NOTE: &str = "%tabrail-origin"; // shown.rs knows no such note: it only has the sidebar draw a frame

type Answer = (String, Option<Option<String>>, Instant); // the path, what is known of its origin (none: nothing, git gave no answer) and when the lookup ended
type Look = Arc<dyn Fn(&str) -> Result<Option<String>, ()> + Send + Sync>; // Err: git gave no answer

struct Entry {
    at: Instant,
    url: Option<Option<String>>, // none: git gave no answer, and none has come since: unknown, as a path never asked
    used: bool, // a frame asked for it since the last `start`
}

pub struct Origins {
    seen: HashMap<String, Entry>, // the last answer for each path
    asked: HashSet<String>,       // the paths a lookup is out for
    due: Vec<String>,             // what this frame found it needs
    keep: Duration,
    look: Look,
    back: (Sender<Vec<Answer>>, Receiver<Vec<Answer>>),
    wake: Sender<Event>, // this sidebar's own loop (control.rs), never tmux: a reply on the link would be taken for the answer to a command
}

impl Origins {
    pub fn new(wake: Sender<Event>) -> Origins {
        Origins::with(wake, KEEP, Arc::new(git::get))
    }

    fn with(wake: Sender<Event>, keep: Duration, look: Look) -> Origins {
        Origins { seen: HashMap::new(), asked: HashSet::new(), due: Vec::new(), keep, look, back: channel(), wake }
    }

    /// The answers that came in since the last frame.
    pub fn take(&mut self) {
        for batch in self.back.1.try_iter() {
            for (path, url, at) in batch { // stamped when its lookup ended: a batch that waited for a frame is that old
                self.asked.remove(&path);
                self.seen.insert(path, Entry { at, url, used: false });
            }
        }
    }

    /// What is kept for `path`: none yet, or its answer (a URL, or none), old as it may be. No answer, or one over a minute old, makes the path due.
    pub fn get(&mut self, path: &str) -> Option<Option<String>> {
        if path.is_empty() { // tmux could not read the pane's directory: `git -C ''` would look in the sidebar's own
            return Some(None);
        }
        let keep = self.keep;
        let known = self.seen.get_mut(path).map(|e| (std::mem::replace(&mut e.used, true), e.at.elapsed() < keep, e.url.clone()));
        if !known.as_ref().is_some_and(|k| k.1) && !self.asked.contains(path) && !self.due.contains(&path.to_string()) {
            self.due.push(path.into());
        }
        known.and_then(|k| k.2)
    }

    /// The end of the frame: forget what no frame has asked about for a minute, and look the due paths up, one after the other, on a thread of their own.
    pub fn start(&mut self) {
        let keep = self.keep;
        self.seen.retain(|_, e| std::mem::take(&mut e.used) || e.at.elapsed() < keep);
        let paths: Vec<(String, Option<Option<String>>)> = // each with what was kept for it: a lookup that agrees with it brings no note
            std::mem::take(&mut self.due).into_iter().map(|p| { let old = self.seen.get(&p).and_then(|e| e.url.clone()); (p, old) }).collect();
        if paths.is_empty() {
            return;
        }
        let names: Vec<String> = paths.iter().map(|(p, _)| p.clone()).collect();
        self.asked.extend(names.iter().cloned());
        let (look, back, wake) = (self.look.clone(), self.back.0.clone(), self.wake.clone());
        let spawned = thread::Builder::new().spawn(move || {
            let (mut news, mut answers) = (false, Vec::new());
            for (path, old) in paths { // one after the other: two processes at a time at most, where a switch is being drawn
                let url = match look(&path) { Ok(url) => Some(url), Err(_) => old.clone() }; // no answer from git leaves what was kept: nothing, at first
                news |= url != old; // a first answer, or another one
                answers.push((path, url, Instant::now()));
            }
            let _ = back.send(answers);
            if news {
                let _ = wake.send(Event::Note(NOTE.into())); // after the answers: the frame it brings finds them
            }
        });
        if spawned.is_err() {
            names.iter().for_each(|p| { self.asked.remove(p); }); // no thread: asked again by the next frame
        }
    }
}

#[cfg(test)]
mod tests;
