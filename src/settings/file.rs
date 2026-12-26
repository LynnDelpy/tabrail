//! tabrail's settings file, `$XDG_CONFIG_HOME/tabrail/settings` (else `~/.config/tabrail/settings`): one `key value` per line, read here and
//! by `tabrail-settings-read` (bash, which the gate's scripts source), so the two must agree. A blank is a space, a tab or a CR (bash's `read` with
//! that IFS): the first word of a line is its key, the rest its value, both without blanks at the ends, and the last line of a key wins. A line this
//! does not know (a comment, a `project URL PUSH MERGE` line, a key of a later version) is kept as it is on every write, and a write reads the
//! file again, changes the line of its key in place or appends one, through a temporary file in the same folder and a rename, so a reader never
//! sees half a file. A file that cannot be read whole (not UTF-8, unreadable) is never written. A write that fails leaves the file as it was.
use std::{fs, io, path::{Path, PathBuf}};

/// The file's path from the two variables that name its folder, not read here: an empty one is none, XDG_CONFIG_HOME first.
pub fn path(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    let base = match (xdg.filter(|s| !s.is_empty()), home.filter(|s| !s.is_empty())) {
        (Some(x), _) => PathBuf::from(x),
        (None, Some(h)) => Path::new(h).join(".config"),
        _ => return None,
    };
    Some(base.join("tabrail/settings"))
}

const BLANK: [char; 3] = [' ', '\t', '\r'];

/// A line as key and value: the first word, then the rest with the blanks at both ends gone.
fn split(line: &str) -> (&str, &str) {
    let line = line.trim_matches(BLANK);
    line.split_once(BLANK).map_or((line, ""), |(k, v)| (k, v.trim_start_matches(BLANK)))
}

pub struct File {
    path: Option<PathBuf>,
    lines: Vec<String>, // as read, each without its newline
    locked: Option<&'static str>, // why it is never written: what was read is not what is there
}

impl File {
    /// The file at `path`; a missing one is no lines (every default) and none is made until a write, one that is not UTF-8 or cannot be read
    /// reads as what it can and is never written.
    pub fn load(path: Option<PathBuf>) -> File {
        let (mut locked, bytes) = (None, path.as_ref().map(fs::read));
        let bytes = match bytes {
            Some(Ok(b)) => b,
            Some(Err(e)) if e.kind() != io::ErrorKind::NotFound => { locked = Some("the settings file cannot be read"); Vec::new() }
            _ => Vec::new(),
        };
        let text = String::from_utf8(bytes).unwrap_or_else(|e| { locked = Some("the settings file is not UTF-8"); String::from_utf8_lossy(e.as_bytes()).into_owned() });
        File { lines: text.split_inclusive('\n').map(|l| l.strip_suffix('\n').unwrap_or(l).to_string()).collect(), path, locked }
    }

    /// The value of the last line of `key`: none where no line has it, empty where the line has no value.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.lines.iter().rev().map(|l| split(l)).find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    /// Set `key` to `value` in what the file holds now (a second page or a hand edit since this one read it is kept); the file and what this
    /// holds are as they were if it fails.
    pub fn set(&mut self, key: &str, value: &str) -> io::Result<()> {
        let path = self.path.as_ref().ok_or_else(|| io::Error::other("no folder for the settings file"))?;
        let path = fs::canonicalize(path).unwrap_or_else(|_| path.clone()); // a link to the file (a config repo's) stays one
        let File { mut lines, locked, .. } = File::load(Some(path.clone()));
        if let Some(why) = locked {
            return Err(io::Error::other(why));
        }
        let line = format!("{key} {value}");
        match lines.iter().rposition(|l| split(l).0 == key) {
            Some(at) => lines[at] = line,
            None => lines.push(line),
        }
        let dir = path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(dir)?;
        let tmp = dir.join(format!(".settings.{}", std::process::id()));
        let text = lines.iter().map(|l| format!("{l}\n")).collect::<String>();
        let mode = fs::metadata(&path).map(|m| m.permissions());
        fs::write(&tmp, text).and_then(|_| mode.map_or(Ok(()), |m| fs::set_permissions(&tmp, m))).and_then(|_| fs::rename(&tmp, &path))
            .inspect_err(|_| { let _ = fs::remove_file(&tmp); })?;
        self.lines = lines;
        Ok(())
    }
}
