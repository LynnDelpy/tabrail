//! The menu the right button opens over a row of the grown corner: one file per row, as the sidebar's
//! (menu.rs), that tabrail-mouse.tmux sources for the row under the mouse. Each sends C-x ROW . KEY back
//! to the corner, so no item's text is quoted into a command.
use super::Corner;
use crate::menu::clean;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::PathBuf;
use std::{env, fs};

/// Where the menus and locks of tabrail go: beside the sidebar's, in $XDG_RUNTIME_DIR; without it a
/// name in /tmp that anyone could have made first, used only if it is a real directory of ours and 700.
pub fn run_dir() -> Option<PathBuf> {
    let uid = fs::metadata("/proc/self").ok()?.uid();
    let (dir, strict) = match env::var("XDG_RUNTIME_DIR").ok().filter(|v| !v.is_empty()) {
        Some(x) => (PathBuf::from(x).join("tabrail"), false),
        None => (PathBuf::from(format!("/tmp/tabrail-{uid}")), true),
    };
    if !dir.is_dir() {
        fs::DirBuilder::new().mode(0o700).create(&dir).ok()?;
    }
    let found = fs::symlink_metadata(&dir).ok()?;
    (!strict || found.is_dir() && found.uid() == uid && found.permissions().mode() & 0o777 == 0o700).then_some(dir)
}

impl Corner {
    pub fn clear_menus(&self) {
        let Some(dir) = &self.run else { return };
        let prefix = format!("{}-{}-", self.server, self.pane);
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with(&prefix) && name.ends_with(".conf") { let _ = fs::remove_file(e.path()); }
        }
    }

    pub fn write_menus(&mut self) {
        let Some(dir) = self.run.clone().filter(|_| self.st.grown()) else { return };
        let sig = format!("{}|{}", self.menu.join(" "), self.st.items.iter().map(|i| i.raw.as_str()).collect::<Vec<_>>().join(" "));
        if sig == self.wrote { return; }   // the selection moved and nothing else: they stand
        self.wrote = sig;
        self.clear_menus();
        for (y, item) in self.menu.iter().enumerate() {
            let s = format!("send-keys -t {} C-x {item} .", self.pane);
            let text = match item.as_str() {
                "+" => format!("display-menu -x M -y M -T '#[align=centre] todo ' '+ Add…' a {{ send-keys -t {} C-x . a }}\n", self.pane),
                "-" => continue,
                n => {   // C-x . a and not a bare a: no menu reaches into an open field
                    let name: String = n.parse::<usize>().ok().and_then(|n| self.st.items.get(n - 1))
                        .map(|i| clean(&i.raw).chars().take(40).collect()).unwrap_or_default();
                    format!("display-menu -x M -y M -T '#[align=centre] {name} ' 'Edit…' e {{ {s} e }} '' High h {{ {s} 1 }} \
                             Normal n {{ {s} 2 }} Low l {{ {s} 3 }} '' Done x {{ {s} x }} Delete d {{ {s} d }} \
                             '' 'Show detail' s {{ {s} i }}\n")
                }
            };
            let _ = fs::write(dir.join(format!("{}-{}-{y}.conf", self.server, self.pane)), text);
        }
    }
}
