//! Right-click menus: one per sidebar row (a tab: new tab, rename, duplicate, move to group, new
//! group, close; a group, menu/group.rs: new tab, new group, new subgroup, rename, move into group,
//! colour, fold, start or stop and reset its timer; empty space: new tab, new group, settings), as tmux
//! display-menu commands at the mouse. A menu only takes clicks when tmux opens it from a mouse key
//! binding, so the sidebar keeps them as files ($XDG_RUNTIME_DIR/tabrail/SERVERPID-PANE-ROW.conf) and
//! tmux.conf's right-button binding runs the one under the mouse. Item commands are tmux { } blocks;
//! menus are rounded as set in tmux.conf.
use crate::{draw::{pin, Row}, model::Tab, settings::file::File, timer::Timers};
use std::{collections::HashSet, env, fs, path::PathBuf};

pub struct Place<'a> {
    pub pane: &'a str,   // the sidebar's pane, for the session of a new tab
    pub helper: &'a str, // tabrail-act
    pub mover: &'a str,  // tabrail-move
    pub nester: &'a str, // tabrail-nest
    pub namer: &'a str,  // tabrail-name
    pub timer: &'a str,  // tabrail-timer
    pub colourer: &'a str, // tabrail-colour
    pub grouper: &'a str, // tabrail-groups
}

/// One sidebar's menu files and what each holds.
pub struct Files {
    prefix: PathBuf, // the tmux server's pid in the name, as pane ids repeat across servers
    written: Vec<String>,
    origins: chat::Origins, // where each Claude's repo is, looked up on a thread that wakes the sidebar's loop (menu/chat/origins.rs)
    lazygit: chat::Lazygit, // whether lazygit is on PATH, asked once a minute while a tab has a mark (menu/chat/lazygit.rs)
}

impl Files {
    pub fn new(server: &str, pane: &str, wake: std::sync::mpsc::Sender<crate::control::Event>) -> Files {
        let dir = PathBuf::from(env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into())).join("tabrail");
        let _ = fs::create_dir_all(&dir);
        Files { prefix: dir.join(format!("{server}-{pane}")), written: Vec::new(), origins: chat::Origins::new(wake), lazygit: chat::Lazygit::new() }
    }

    /// Write the files whose menu changed, one per terminal row (`mouse_y`; `rows` counts from 1).
    pub fn write(&mut self, height: usize, rows: &[Row], tabs: &[Tab], folded: &HashSet<String>, timers: &Timers,
                 p: &Place, file: Option<&File>) {
        self.written.resize(height, String::new());
        let chats = chat::read(tabs, file, &mut self.origins, &mut self.lazygit); // once a write: the chat gate's entries of the Claude tabs, from the file the frame read
        for (y, file) in self.written.iter_mut().enumerate() {
            let text = chat::extend(for_row(rows.get(y + 1), tabs, folded, timers, p), rows.get(y + 1), &chats, height);
            if *file != text && fs::write(format!("{}-{y}.conf", self.prefix.display()), &text).is_ok() {
                *file = text;
            }
        }
    }
}

/// Names go into quoted tmux strings: drop what could end the quote or the command.
pub fn clean(s: &str) -> String {
    s.chars().filter(|c| !matches!(c, '\'' | '"' | '{' | '}' | ';' | '\\' | '$' | '#')).collect()
}

/// The menu for a row of the sidebar.
pub fn for_row(row: Option<&Row>, tabs: &[Tab], folded: &HashSet<String>, timers: &Timers, p: &Place) -> String {
    let h = p.helper;
    let new_tab = |group: &str| format!("'New tab' n {{ run-shell -b '{h} new {} {}' }}", clean(group), p.pane);
    // names are typed in tabrail-name's popup: KIND TARGET CLIENT, the name it starts with and the
    // sidebar's pane for a new tab (%12 written p12 as tabrail-groups new-group takes it)
    let namer = |kind: &str, target: &str, text: &str| format!("{{ run-shell -b \"{} {kind} '{target}' \
                                                                '#{{client_name}}' '{text}' {}\" }}", p.namer, p.pane.replace('%', "p"));
    // a new group: a tab (@id) moves into it, from elsewhere a new tab opens in it (the sidebar's pane)
    let new_group = |target: &str| format!("'New group…' g {}", namer("new", &target.replace('%', "p"), ""));
    // tabrail-tmux close: the reader pane moves on before the tab closes
    let close = |id: &str, name: &str| format!("Close x {{ confirm-before -p 'Close {name}? (y/n)' \
                                               {{ run-shell -b '#{{@tabrail_dir}}/tabrail-tmux close {id}' }} }}");
    let (title, items) = match row {
        Some(Row::Tab(id)) if pin::is(tabs, id) => { // the pinned dashboard (draw/pin.rs): Close only
            let name = clean(tabs.iter().find(|t| &t.id == id).map_or("", |t| t.name.as_str()));
            (name.clone(), vec![close(id, &name)])
        }
        Some(Row::Tab(id) | Row::Agent(id)) => {
            let tab = tabs.iter().find(|t| &t.id == id);
            let name = clean(tab.map(|t| t.name.as_str()).unwrap_or(""));
            (name.clone(), vec![
                new_tab(tab.map(|t| t.group.as_str()).unwrap_or("Default")),
                "''".into(),
                format!("Rename r {}", namer("tab", id, &name)),
                format!("Duplicate d {{ run-shell -b '{h} dup {id}' }}"),
                format!("'Move to group…' m {{ run-shell -b \"{} {id} '#{{client_name}}'\" }}", p.mover),
                new_group(id),
                "''".into(),
                close(id, &name),
            ])
        }
        Some(Row::Group(raw, ..)) => {
            let name = clean(raw);
            let items = group::items(raw, vec![new_tab(&name), new_group(p.pane)], &namer, folded, timers, p);
            (name, items)
        }
        _ => ("Tabs".into(), vec![new_tab("Default"), new_group(p.pane), "''".into(), // Settings…: tabrail --settings in a popup (tabrail-settings)
                                  "Settings… s { run-shell -b \"#{@tabrail_dir}/tabrail-settings '#{client_name}'\" }".into()]),
    };
    format!("display-menu -x M -y M -T '#[align=centre] {title} ' {}\n", items.join(" "))
}

mod chat;
mod group;
