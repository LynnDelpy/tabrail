//! What the keys do (keys.rs gives them): the grown corner takes the keyboard on C-g and gives it back on
//! C-n, Esc or a click elsewhere, moves its selection, opens the one-line field, and every write goes
//! through tabrail-todo, which stays the list file's only writer. A refusal of its is shown on the keys
//! row until the next key and nothing is written; the list's own change brings the new block.
use super::keys::Ev;
use super::state::Size;
use super::tmux::tmux;
use super::Corner;

impl Corner {
    pub fn press(&mut self, ev: Ev) {
        match ev {
            Ev::Grow => self.grow(),
            Ev::Shrink => self.shrink(true),
            Ev::Refit => self.st.again = true,
            Ev::Esc if self.st.field.is_some() => self.drop_field(),
            Ev::Esc => self.shrink(false),
            Ev::Up => self.st.step(-1),
            Ev::Down => self.st.step(1),
            Ev::Click(0, y) if self.st.grown() && self.st.field.is_none() => {
                if let Some(i) = self.menu.get(y.wrapping_sub(1)).and_then(|m| m.parse::<usize>().ok()) {
                    self.select(i);
                }
            }
            Ev::Click(..) => {}
            Ev::Menu(..) if self.st.field.is_some() => {}   // no menu reaches into an open field
            Ev::Menu(row, key) => {
                if let Some(i) = row.filter(|_| self.st.grown()) { self.select(i); }
                key.into_iter().for_each(|k| self.press(Ev::Char(k)));
            }
            Ev::Char(c) if self.st.grown() => if self.st.field.is_some() { self.typed(c) } else { self.acted(c) },
            Ev::Char(_) => {}
        }
    }

    pub fn select(&mut self, i: usize) {
        self.st.idx = i;
        self.st.sel.clear();
        self.st.msg.clear();
        self.st.pick();
        self.st.again = true;
    }

    pub fn drop_field(&mut self) {
        (self.st.field, self.st.fkey, self.st.txt, self.st.msg, self.st.again) = (None, String::new(), String::new(), String::new(), true);
    }

    fn grow(&mut self) {
        if !self.st.grown() {
            self.st.size = Size::Big;
            self.st.idx = self.st.idx.max(1);
            self.opt(&["set", "-p", "-t", &self.pane, "@corner_big", "big"]);
            self.st.again = true;
        }
    }

    /// Esc, or the keyboard gone to another pane (the hook): the Small block again, no menus left.
    fn shrink(&mut self, hook: bool) {
        if self.st.grown() {
            self.drop_field();
            (self.st.size, self.st.det, self.wrote) = (Size::Small, Default::default(), String::new());
            self.opt(&["set", "-pu", "-t", &self.pane, "@corner_big"]);
            self.clear_menus();
        }
        self.back(hook);
    }

    /// The keyboard to the pane that had it, while this corner holds it. From the hook only where its
    /// window is not in front: there it is a tab switched away from, while in the tab in front it has
    /// just been clicked into, its C-g behind the C-n, and keeps it.
    fn back(&self, hook: bool) {
        let Some(out) = tmux(&["display", "-p", "-t", &self.pane, "#{pane_active} #{window_id} #{window_active}"]) else { return };
        let f: Vec<&str> = out.split(' ').collect();
        if f.first() == Some(&"1") && (!hook || f.get(2) != Some(&"1")) {
            let _ = tmux(&["last-pane", "-t", f.get(1).copied().unwrap_or("")]);
        }
    }

    pub fn opt(&self, args: &[&str]) {
        let _ = tmux(args);
    }
}
