//! The grown corner's own keys and the one-line field `a` and `e` open, and every write: all of them
//! through tabrail-todo, which stays the list file's only writer (act.rs has the keyboard's side).
use super::state::{Field, Size};
use super::tmux::tmux;
use super::Corner;
use std::process::{Command, Stdio};

impl Corner {
    pub fn acted(&mut self, c: char) {
        let sel = self.st.sel.clone();
        match c {
            'j' => self.st.step(1),
            'k' => self.st.step(-1),
            'a' => self.open(Field::Add, String::new(), String::new()),
            'e' => {
                let text = self.st.items.get(self.st.idx.wrapping_sub(1)).map(|i| i.raw.clone()).unwrap_or_default();
                self.open(Field::Edit, sel, text);
            }
            'x' => self.todo(&["done", &sel]),
            'd' => self.todo(&["delete", &sel]),
            '1' => self.todo(&["level", &sel, "high"]),
            '2' => self.todo(&["level", &sel, "normal"]),
            '3' => self.todo(&["level", &sel, "low"]),
            'i' | '\n' => {   // the detail and the origin of the selected item under it, or away again
                self.st.size = if self.st.size == Size::Detail { Size::Big } else { Size::Detail };
                self.opt(&["set", "-p", "-t", &self.pane, "@corner_big", if self.st.size == Size::Detail { "detail" } else { "big" }]);
                (self.st.msg, self.st.again) = (String::new(), true);
            }
            _ => {}
        }
    }

    fn open(&mut self, kind: Field, key: String, text: String) {
        (self.st.field, self.st.fkey, self.st.txt, self.st.msg, self.st.again) = (Some(kind), key, text, String::new(), true);
    }

    pub fn typed(&mut self, c: char) {
        match c {
            '\n' => self.keep(),
            '\x7f' | '\x08' => { self.st.txt.pop(); (self.st.msg, self.st.again) = (String::new(), true); }
            c if !c.is_control() => { self.st.txt.push(c); (self.st.msg, self.st.again) = (String::new(), true); }
            _ => {}
        }
    }

    /// Enter in the field: the add or the edit it was opened for, the item it was opened on, never the one
    /// the selection has moved to since. Lynn's own adds are normal, origin me and tagged with this tab's
    /// group, with no cap (--me); the `--` so that a text starting with a dash is a text and not a flag.
    fn keep(&mut self) {
        let (t, key) = (self.st.txt.clone(), self.st.fkey.clone());
        self.st.msg.clear();
        if t.trim().is_empty() {
        } else if self.st.field == Some(Field::Add) {
            let group = tmux(&["show", "-wv", "-t", &self.pane, "@group"]).unwrap_or_default();
            self.todo(&["add", "--me", "--tag", &group, "--", &t]);
        } else {
            self.todo(&["edit", &key, &t]);
        }
        if self.st.msg.is_empty() { self.drop_field(); }   // a refusal keeps the field and what was typed
    }

    /// One write; its refusal is kept for the keys row, with no tab in it: that row is one column after another.
    pub fn todo(&mut self, args: &[&str]) {
        self.st.msg.clear();
        if args.get(1).is_none_or(|a| a.is_empty()) { return; }
        let out = Command::new(self.dir.join("tabrail-todo")).args(args).env("LC_ALL", "C.UTF-8")
            .stdin(Stdio::null()).stdout(Stdio::null()).output();
        let err = out.map(|o| String::from_utf8_lossy(&o.stderr).trim_end_matches('\n').replace('\t', " ")).unwrap_or_default();
        (self.st.msg, self.st.again) = (err, true);
    }
}
