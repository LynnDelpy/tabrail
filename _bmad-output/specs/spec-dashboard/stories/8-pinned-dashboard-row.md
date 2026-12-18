---
title: 'The dashboard is a pinned row in the sidebar'
type: 'feature'
created: '2026-12-18'
status: 'ready-for-dev'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The dashboard is listed in the sidebar like a terminal tab in Default, named `dashboard`, with a `· btop` or `· sleep` program mark when the system panel is the active pane, and it can be dragged into a group (SPEC CAP-11).

**Approach:** The sidebar draws the dashboard as one row of its own above every group, with a glyph and colour no tab row has, no program mark and no group; nothing drags it or drops on it, and its right-click menu offers Close only.

## Boundaries & Constraints

**Always:**
- The window keeps `@group Default` (`tabrail-dash:58-59`, `tabrail-dash-keep:28`; groups-keep skips Default at `tabrail-groups-keep:19`): only the sidebar ignores it for the dashboard, so resurrect, groups-keep and Alt+0 are untouched.
- The pinned rows are built in a new `src/draw/pin.rs` (`draw.rs` is already 102 lines: do not grow it) and emitted right after the header line (`draw.rs:68-69`), before the group tree. The row is a `Row::Tab`, so click, select-window, the tab menu and the hit tests keep working through `drawn()` (`ghost.rs:54`, positional): a click on the row below the pinned row still lands on that row (test it).
- `Tab` gets a `dash` flag: `@dash` goes into `FIELDS` (`model.rs:6-12`), one more field in the window query and nothing else per tab switch.
- It is excluded from the group count (`draw.rs:70`), the per-group tab filter (`draw.rs:85`) and from Default's fold (`@sidebar_fold`); a Default with no other tab is not drawn for it.
- No drag source (`drag.rs:50-54`, `drag/tab.rs:11`) and no drop target (`ghost/tab.rs:25`: never a `Spot::After`); tab menu: Close only (`menu.rs:63-77` offers Rename, Duplicate, Move and Close for tabs).
- The row has its own glyph and colour (a key in the `fg` table, `draw.rs:21-27`), never a group tint or the `❯` lavender except as the current tab like any row; no program mark even when the system panel is the active pane (`model.rs:52` takes the active pane's program).
- A work tab that is only called `dashboard` is a plain tab (`tabrail-dash:18-19`, `test/tabrail-dash-test:48-49`).
- README (sidebar and dashboard sections), AGENTS.md, CHANGELOG.md line and `Check:`; tests on throwaway servers.

**Never:** a change to another row, header, fold, drag or menu; a change to the tab order, `window_index` or Alt+0; a second row per session; `@group` rewritten.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Shown | a dashboard and tabs in groups | row 1 under the header is the dashboard, above every group | N/A |
| Count | Default holds only the dashboard | no Default header for it, no group count change | N/A |
| Click | a click on the row | the dashboard shows; a click on the row below goes to that row's tab | N/A |
| Drag | a drag from the row, or a tab dragged onto it | nothing moves, no ghost | N/A |
| Menu | right click on the row | Close | N/A |
| Active panel | btop or `sleep` active | no program mark | N/A |
| None | no dashboard | no row | N/A |
| Called dashboard | a work tab named `dashboard` | an ordinary tab row | N/A |

</frozen-after-approval>

## Code Map

- `src/model.rs` -- `tabs()` (:45-64) one `Tab` per window; skips sidebar, reader, slot and corner panes (:48); the active content pane wins (:52); empty `@group` is "Default" (:55); `FIELDS` (:6-12).
- `src/draw.rs` (102) -- header (:68-69), group count (:70), per-group tab filter (:85), `fg` table (:21-27); `src/draw/tree.rs` (:29-37, :54) the tree and indent. `src/row.rs:11-22` `row::tab` builds the row (name, colours :15-16); `src/program.rs:11-12` the program mark.
- `src/drag.rs:50-54`, `src/drag/tab.rs:11,26-30`, `src/ghost/tab.rs:25` -- drag source and drop spots; `src/menu.rs:63-77` the tab menu; `src/ghost.rs:54` `drawn()` positional.
- `tabrail-dash:58-59`, `tabrail-dash-keep:28` set `@group Default` (`set -woq`: it does not overwrite a moved one); `src/name.rs:21-22` why the name is `dashboard`.
- Tests that read sidebar rows: `test/tabrail-dash-test` (sidebar row), `tabrail-tree-test`, `tabrail-tab-drag-test`; `src/draw/tests` where unit tests of `draw` live.

## Tasks & Acceptance

**Execution:**
- [ ] `src/model.rs` (`dash` field), new `src/draw/pin.rs`, `src/draw.rs` (call and exclusions, without growing it past what it is), `src/row.rs` (glyph, no program mark).
- [ ] drag and menu guards in the three places and `menu.rs`.
- [ ] unit tests (`pin`, the count), `test/tabrail-dash-test-edge` or a new `tabrail-dash-test-row`: the rows in a `capture-pane`, a click, a drag, the menu; `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given a dashboard and tabs in two groups, then the sidebar's first row under its header is the dashboard with its glyph and no mark, above both groups, in none of them.
- Given a drag started on that row or a tab dropped on it, then no tmux command moves anything.
- Given its right-click menu, then Close is the only entry and works.
- Given a tab called `dashboard` and no `@dash`, then it is drawn as a tab in its group.
- Given the perf test at 75 tabs, then the switch figures are no worse than main's.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-dash-test`, `tabrail-tree-test`, `tabrail-tab-drag-test`, `tabrail-group-drag-test`, `tabrail-subgroup-test`, `tabrail-groups-keep-test`, `tabrail-perf-test 5 75`, one at a time -- expected: no FAIL.
