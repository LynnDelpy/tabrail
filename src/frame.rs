//! A frame of the sidebar: what tmux reports (the tabs, the fold state, the size, whether a drag from
//! a sidebar is still going) and the screen drawn from it (draw.rs), its menus written (menu.rs). It
//! is kept until the next one: a drag's ghost (ghost.rs) is drawn from it alone.
use crate::control::Tmux;
use crate::draw::{self, view, Screen};
use crate::drag::REFRESH;
use crate::groups::{self, Group};
use crate::menu::{self, Place};
use crate::model::{self, Tab};
use crate::shown::Wake;
use crate::{record, timer, width};
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, path::PathBuf};

pub struct Frame {
    pub tabs: Vec<Tab>,
    pub groups: Vec<Group>,
    pub folded: HashSet<String>,
    pub screen: Screen,
    pub size: (usize, usize),
    pub now: i64,
    pub timers: timer::Timers, // a dragged group's ghost draws its header anew (ghost/group.rs)
    // @sidebar_drag reads 1: a drag from a sidebar is going and has not been seen outside it. Any
    // other value (out, or unset once a release or another press was handled) ends it (turn.rs)
    pub held: bool,
}

/// Where the frames come from: the sidebar's pane and what it asks tmux.
pub struct Source<'a> {
    pub pane: &'a str,
    pub list: String,  // the list-panes command for the tabs
    pub conf: PathBuf, // the groups file when @tabrail_groups names none
    pub place: Place<'a>,
    pub menus: menu::Files,
    pub keep: width::Width, // one width for every tab's sidebar
    // the next frame may move the view to the current tab (draw/view.rs): a sidebar's first frame and the first after it was hidden
    pub follow: bool,
}

/// What one `display -p` reports, before width::FORMAT's fields: the clock, the folds, the width, the
/// height, the groups file, the scroll offset (draw/view.rs) and the drag mark.
const HEAD: &str = "%H:%M  %a %d.%m.\t#{@sidebar_fold}\t#{pane_width}\t#{pane_height}\t\
                    #{@tabrail_groups}\t#{@sidebar_scroll}\t#{@sidebar_drag}";
const SCROLL: usize = 5; // h[SCROLL] is the scroll offset (draw/view.rs)
const MARK: usize = SCROLL + 1; // h[MARK] is the drag mark, h[MARK + 1..] width.rs's fields
// A field added to either string without moving MARK would hand width.rs the mark and switch every
// drag off, with every unit test still green: these two counts must hold.
const _: () = assert!(fields(HEAD) == MARK + 1 && fields(width::FORMAT) == width::FIELDS);

/// How many tab-separated fields `f` names.
const fn fields(f: &str) -> usize {
    let (b, mut i, mut n) = (f.as_bytes(), 0, 1);
    while i < b.len() {
        n += (b[i] == b'\t') as usize;
        i += 1;
    }
    n
}

/// Set the offset every sidebar draws its list from, and have them all redraw on it.
pub fn scroll_to(t: &mut Tmux, to: usize) {
    t.ask(&format!("set -g @sidebar_scroll {to}"));
    t.ask(REFRESH);
}

impl Source<'_> {
    /// A new frame from tmux; none to draw if the sidebar was resized, or is hidden and only its tab's
    /// layout changed.
    pub fn ask(&mut self, t: &mut Tmux, wake: Wake) -> Option<Frame> {
        self.follow |= wake == Wake::Again; // kept until a frame comes of it: a resize may take this turn's
        let head = t.ask(&format!("display -p -t {} '{HEAD}\t{}'", self.pane, width::FORMAT));
        if head.is_empty() {
            return None; // the hub was lost (control.rs): no frame of defaults, the next turn asks again
        }
        let h: Vec<&str> = head.first().map(|l| l.split('\t').collect()).unwrap_or_default();
        let folded: HashSet<String> = h.get(1).unwrap_or(&"").split('|').map(str::to_string).collect();
        let size: (usize, usize) = (h.get(2).and_then(|v| v.parse().ok()).unwrap_or(26),
                                    h.get(3).and_then(|v| v.parse().ok()).unwrap_or(40));
        if self.keep.keep(t, self.pane, size.0, h.get(MARK + 1..).unwrap_or_default()) || wake == Wake::Layout {
            return None;
        }
        let mut tabs = model::tabs(&t.ask(&self.list));
        record::attach(&mut tabs, &record::read()); // every redraw too: no hook fires when a record changes
        let conf = h.get(4).filter(|p| !p.is_empty()).map(PathBuf::from).unwrap_or(self.conf.clone());
        let groups = groups::read(&fs::read_to_string(conf).unwrap_or_default());
        let timers = timer::Timers::read(); // every redraw: tabrail-timer changes it from any sidebar
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        let scroll = view::Scroll { at: view::read(h.get(SCROLL).unwrap_or(&"")), follow: self.follow };
        self.follow &= tabs.is_empty(); // spent, unless the hub lost the tabs between the two asks
        let (file, show) = draw::block::read(&tabs); // the settings file, once a frame and only where a chat runs: the block's setting and the menus' entries
        let screen = draw::screen_with(&tabs, &groups, &folded, &timers, h.first().unwrap_or(&""), size, now, scroll, show);
        if let Some(to) = screen.view.moved { // a switch to a tab out of view (the wheel's write is the other: turn/wheel.rs)
            scroll_to(t, to);
        }
        self.menus.write(size.1, &screen.rows, &tabs, &folded, &timers, &self.place, file.as_ref());
        Some(Frame { tabs, groups, folded, screen, size, now, timers, held: h.get(MARK) == Some(&"1") })
    }
}
