//! What a corner program knows between keys: the open list (tabrail-todo list: id, level, tag and text
//! in fixed columns), the grown block's selection and the field `a` and `e` open. The selected item is
//! the one `sel` names while the list still holds it (an add, a level or a hand edit beside it never
//! moves the selection), else the one row `idx` holds now.

#[derive(Clone, Copy, PartialEq)]
pub enum Size {
    Small,
    Big,
    Detail, // grown, with the selected item's origin and detail under it
}

#[derive(PartialEq)]
pub enum Field {
    Add,
    Edit,
}

pub struct Item {
    pub key: String,  // how tabrail-todo addresses it: its id, or the whole text of a line typed by hand
    pub level: String,
    pub tag: String,
    pub raw: String,  // the text as the list prints it
}

impl Item {
    pub fn text(&self) -> &str {
        self.raw.trim_end_matches(' ')
    }
}

/// `n` characters of `line` from the character `from` on, trailing blanks off: awk's trim(substr()).
fn cols(line: &str, from: usize, n: usize) -> String {
    line.chars().skip(from).take(n).collect::<String>().trim_end_matches(' ').to_string()
}

pub fn parse(list: &str) -> Vec<Item> {
    list.lines().map(|l| {
        let (id, raw) = (cols(l, 0, 6), l.chars().skip(28).collect::<String>());
        let key = if id == "-" { raw.clone() } else { id };
        Item { key, level: cols(l, 8, 6), tag: cols(l, 16, 10), raw }
    }).collect()
}

pub struct State {
    pub items: Vec<Item>,
    pub size: Size,
    pub idx: usize,
    pub sel: String,
    pub top: usize,
    pub field: Option<Field>,
    pub fkey: String, // the item an edit was opened on
    pub txt: String,
    pub msg: String,  // a refusal of tabrail-todo's, on the keys row until the next key
    pub det: [String; 2],
    pub again: bool,  // draw again at once
}

impl State {
    pub fn new() -> State {
        State { items: Vec::new(), size: Size::Small, idx: 1, sel: String::new(), top: 1, field: None,
                fkey: String::new(), txt: String::new(), msg: String::new(), det: Default::default(), again: true }
    }

    pub fn grown(&self) -> bool {
        self.size != Size::Small
    }

    pub fn pick(&mut self) {
        if !self.grown() {
            return;
        }
        if let Some(i) = self.items.iter().position(|it| !self.sel.is_empty() && it.key == self.sel) {
            self.idx = i + 1;
            return;
        }
        self.idx = self.idx.clamp(1, self.items.len().max(1));
        self.sel = self.items.get(self.idx - 1).map(|it| it.key.clone()).unwrap_or_default();
    }

    /// The selection `by` rows on, never while a field is open or the corner small.
    pub fn step(&mut self, by: i64) {
        if self.grown() && self.field.is_none() {
            self.sel.clear();
            self.idx = (self.idx as i64 + by).max(0) as usize;
            self.pick();
            self.msg.clear();
            self.again = true;
        }
    }
}

#[cfg(test)]
mod tests;
