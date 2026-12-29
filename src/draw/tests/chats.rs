//! draw.rs `screen`: 12 chats in 6 groups on a pane of 40 rows are the groups' own rows and no more (look story 6 took the agents block out: no `AGENTS`, no `PROJECTS`,
//! the blank line before the first group as in release 2026-12-24).
use crate::{draw::{screen, view::Scroll, Row}, groups::read, model::{tabs, FIELDS}, timer::Timers};

/// Window INDEX in GROUP running claude, `@claude` STATE (the fields as `model::FIELDS` lists them: id, index, name, group, active, @claude, pane id, command, automatic-rename off: the window keeps its name).
fn chat(index: usize, group: &str, state: &str) -> String {
    let mut f = vec![String::new(); FIELDS.len()];
    for (i, v) in [(0, format!("@{index}")), (1, index.to_string()), (2, format!("c{index:02}")), (4, group.into()), (6, "1".into()), (7, state.into()), (15, format!("%{index}")), (17, "claude".into()), (19, "0".into())] {
        f[i] = v;
    }
    f.join("\t")
}

#[test]
fn twelve_chats_in_six_groups_draw_the_groups_alone_and_the_blank_line_before_the_first() {
    let states = ["waiting", "done", "writing", "idle", "failed", "thinking"];
    let lines: Vec<String> = (1..=12).map(|i| chat(i, &format!("g{}", (i + 1) / 2), states[i % 6])).collect();
    let groups = read(&(1..=6).map(|g| format!("g{g} #4f4821 ✚\n")).collect::<String>());
    for dash in [false, true] {
        let mut all = tabs(&lines);
        if dash {
            let mut d = tabs(&[chat(99, "", "")]).remove(0);
            (d.dash, d.group, d.name) = (true, String::new(), "dashboard".into()); // in no group, as the dashboard's tab is (model.rs)
            all.insert(0, d);
        }
        assert_eq!(all.iter().filter(|t| t.claude_any && !t.dash).count(), 12, "the fixtures are chats");
        let s = screen(&all, &groups, &Default::default(), &Timers::parse(""), "", (30, 40), 1000, Scroll::default());
        assert!(s.lines.iter().all(|l| !l.contains("AGENTS") && !l.contains("PROJECTS")), "dashboard {dash}: {:?}", s.lines);
        let first = s.rows.iter().position(|r| matches!(r, Row::Group(..))).unwrap();
        assert_eq!((first, matches!(&s.rows[first], Row::Group(g, ..) if g == "g1"), s.lines[first - 2].is_empty()), (if dash { 4 } else { 2 }, true, true), "dashboard {dash}: the header (blank), then the dashboard's row and a blank where there is one, then the first group");
        assert_eq!(s.rows.iter().filter(|r| matches!(r, Row::Tab(_))).count(), 12 + usize::from(dash), "every chat is its own tab row, in its group");
        assert_eq!(s.lines.len(), 40, "the pane's rows, the clock last");
    }
}
