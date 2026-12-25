---
id: SPEC-sidebar-scroll
companions:
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete contract for what to build, test and validate. Derived from `.memlog.md`.

# Sidebar scroll: tabs below the pane stay reachable

## Why

Lynn has about 75 tabs in some 35 groups. `draw::screen` cuts the list at the pane's height (`lines.resize`): a tab below the last line cannot be seen or clicked, nothing says it exists, and the wheel does nothing (`input::click` drops buttons 64 and 65). She asked for scrolling in the sidebar (2026-12-24, "scrolling in der sidebar wäre super"). Folding groups is the only way to see more today.

## Capabilities

- **CAP-1**
  - **intent:** The sidebar is a window onto its list: the header line, the dashboard's row and the clock stay, the groups and tabs between them scroll, and a marker says how many rows are out of view above and below.
  - **success:** On a throwaway server with 40 tabs in 8 groups and a 24-row sidebar, the option `@sidebar_scroll` at 10 draws the list from its eleventh line: a dim `▲ N more` on the first scrolling line, a dim `▼ N more` on the last, N the tab and group rows not on screen (the row a marker stands on counts); at 0 only `▼`; at the end only `▲`; a list that fits has no marker and is byte for byte what `screen` draws today (the pinned unit tests).
- **CAP-2**
  - **intent:** The wheel over the sidebar scrolls it, three lines a notch, and every tab's sidebar shows the same place.
  - **success:** A real SGR wheel report (button 65, then 64) sent through the outer server to the sidebar moves `@sidebar_scroll` by 3 per notch, stops at both ends, does nothing in a list that fits, nothing with a modifier held or while a drag is on; switching to another tab (its row in view) leaves the list where it was; a wheel over a work pane is that pane's, as before.
- **CAP-3**
  - **intent:** The current tab stays in reach: a switch to a tab out of view scrolls it into view, a switch to one in view leaves the view, and a redraw never undoes a wheel scroll.
  - **success:** With the view at the top and the current tab at line 30, the first draw after `tabrail-tmux restart` shows it (and its group's header where both fit); from the last visible tab, Alt+Down (`tabrail-nav`) shows the next one, one line further; a tab opened in view moves nothing; ten seconds of ticks, a timer and a Claude state change after a wheel scroll leave `@sidebar_scroll` as it was.
- **CAP-4**
  - **intent:** What acts on a row acts on the row on screen: a click, the fold arrow and the time, a right-click menu, a drag and its ghost and drop.
  - **success:** Scrolled by 10, a left click on a screen row switches to the tab drawn there, a click on a group's arrow folds that group, a right click opens that row's menu, a tab dragged onto a row lands after the tab drawn there, a group dragged with its tree cut at an edge neither panics nor leaves a list longer than the pane (`tabrail-tab-drag-test`, `tabrail-reader-test`, unit tests).

## Constraints

- The offset is one tmux global option, `@sidebar_scroll`, read in the `display -p` every frame already asks (`frame.rs` `HEAD`: one field, `MARK` moves and its assert holds), shared by every tab's sidebar as `@sidebar_fold` is; no extra tmux call per redraw, no file.
- The view is made where the screen is made (`draw::screen`: `lines` and `rows` cut together), so menus (`menu.rs`), clicks (`turn.rs`), the ghost and the drag see the screen as drawn and none of them learns an offset. `draw.rs` is over 100 lines: the view is a sibling file (`draw/view.rs`).
- The follow of CAP-3 is decided where a tab is shown (`Wake::Again`, a sidebar's first frame): only a change of the current tab moves the view by itself.
- A list that fits draws exactly as now. Idle cost unchanged: `tabrail-perf-test` at 75 tabs, ABBA, no regression; the wheel is an event like a click, no tick.
- Public repo: synthetic names only; no test runs against her tmux; files under 100 lines; README, AGENTS.md (the option) and CHANGELOG with `Check:` bullets.

## Non-goals

- Scrolling by keyboard (the sidebar never holds it); a scrollbar; a click on a marker; auto-scroll while dragging at an edge; a key that jumps to the current tab; remembering the offset over a server restart; the dashboard's panels (their wheel exists); tmux's copy-mode scrollback.

## Success signal

On Lynn's machine with every group unfolded, the wheel shows the groups below the pane, `▼ N more` says there are some, Alt+Down on the last visible tab shows the next, and every visible row clicks, drags and opens its menu as before.

## Assumptions

- Three lines a notch, as terminals do; one number in one place.
- Header, dashboard row and clock are pinned (the dashboard row is how she gets to the dashboard); groups and tabs scroll.
- Follow means least movement, with the tab's group header kept in view where both fit; a tab that opens in view moves nothing.
- A marker counts tab and group rows, not the blank lines between trees, and replaces a line of the list; no marker where the list has 3 lines or fewer of room.
- The wheel arrives as a mouse report (button 64 and 65) because the sidebar asks for mouse reporting, as the dashboard's panels read it; a tmux binding only if the story's own probe shows one is needed.

## Open Questions

1. A drag to a row out of view (auto-scroll at the edge) is not specced: fold, or drag in two steps.
2. A click on `▼ N more` scrolling a page: left out, one event and one test if she wants it.
