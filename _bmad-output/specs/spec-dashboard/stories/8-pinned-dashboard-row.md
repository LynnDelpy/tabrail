---
title: 'The dashboard is a pinned row in the sidebar'
type: 'feature'
created: '2026-12-18'
status: 'done'
baseline_commit: 'f17a8d939d0abc0f73e1827c7e2fd6e490c277ec'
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
- [x] `src/model.rs` (`dash` field), new `src/draw/pin.rs`, `src/draw.rs` (call and exclusions, without growing it past what it is), `src/row.rs` (glyph, no program mark).
- [x] drag and menu guards in the three places and `menu.rs`.
- [x] unit tests (`pin`, the count), `test/tabrail-dash-test-edge` or a new `tabrail-dash-test-row`: the rows in a `capture-pane`, a click, a drag, the menu; `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given a dashboard and tabs in two groups, then the sidebar's first row under its header is the dashboard with its glyph and no mark, above both groups, in none of them.
- Given a drag started on that row or a tab dropped on it, then no tmux command moves anything.
- Given its right-click menu, then Close is the only entry and works.
- Given a tab called `dashboard` and no `@dash`, then it is drawn as a tab in its group.
- Given the perf test at 75 tabs, then the switch figures are no worse than main's.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-dash-test`, `tabrail-tree-test`, `tabrail-tab-drag-test`, `tabrail-group-drag-test`, `tabrail-subgroup-test`, `tabrail-groups-keep-test`, `tabrail-perf-test 5 75`, one at a time -- expected: no FAIL.

## Implementation Notes

- **Process:** implemented inline (the tests run one at a time with the groups file hashed around each); the reviewers are read-only subagents.
- **The row (`src/draw/pin.rs`, new):** `top(tabs, width)` returns the header's blank line and one row per `@dash` tab, as ` ▦ dashboard` (the glyph in the new `pin` colour,
  `94e2d5`, where a tab row has a blank; ❯ lavender and bold instead while it is the current tab), no program mark, no status. `draw::screen` starts from it
  (`let (mut lines, mut rows) = pin::top(..)` replaces the two lines that made the header: `draw.rs` stays at 102). The row is a `Row::Tab`, so `select-window`,
  the menu files and the hit tests stay positional: the first group's header is the row under the blank one below it and a click there folds it (tested).
- **`Tab.dash`, and `Tab.group` empty for it (`model.rs`):** `@dash` is the last of FIELDS (27 now). The window keeps `@group Default`, but the Tab the sidebar sees has
  no group, so the count (`draw.rs:70`), the per-group filter (`:85`), Default's fold, `drag/tab.rs` (`own`, `home`) and `ghost/group.rs` (its tree's tab count)
  leave it out without a filter each; `program` is empty for it (`program.rs` already ignored `tabrail`, not btop or sleep).
- **Drag (`pin::unpin`):** `ghost/tab.rs` and `ghost/group.rs` read the drawn rows through `pin::unpin`, which blanks the dashboard's row (same positions). So a tab
  dragged from it is not found (no ghost, `drop` sends nothing), a tab's spot is never "after the dashboard", and a group dragged to the top, where the pinned row now
  stands between the header and the first group, still finds `Tree(None, first group)` (without this `levels` returned none there: the top could not be reached).
  `drag/tab.rs` also refuses the dashboard as source and as `Spot::After` (the same belt twice, no new line).
- **A tab let go over it, and a group's ghost:** over the pinned row (a blank one to the drag code) a tab's ghost stays where it last stood, at first its own place, as over any
  blank row: the release lands there, never on the dashboard (`pinned.rs` tests the direct jump and the one over a spot). A group's ghost takes the first row under the pinned
  rows at the least (`pin::below`, 0 without a dashboard so the top stays as it was): without it the ghost was inserted above the dashboard's line.
- **`@dash`** is read as tmux reads an option in a format: any value but empty and `0`.
- **Menu (`menu.rs`):** a `close` closure shared by the tab menu and the dashboard's, which has Close only (the title is its name). A right click on the blank row under it is
  the empty-space menu as before.
- **Blank line under the pinned row:** `draw.rs`'s "one blank line after each top-level tree" now also stands between the pinned row and the first group.
- **Tests:** `src/draw/pin/tests.rs` (row text and colour, no mark with btop, a tab only called dashboard, the count, `unpin`, the menu), `src/ghost/tests/pinned.rs` (the row's
  place, a drag from it, a tab let go on it or the blank row under it, a group dragged to the top), `test/tabrail-dash-row-test` (new main, 12 checks, real SGR). The
  system panel runs `sleep` while another tab is shown (the old `· sleep`) and its script while the page is: the check covers both. `ghost/tests.rs` merges its `mod`
  lines into one to stay under 100.
- **Public repo:** synthetic names only (`tab1`, `Work`, `Play`).

## Review Triage Log

Three layers (blind, edge-case, verification-gap) on one diff (the story file left out, as the claims go to the edge-case layer alone); every finding has one row. No
intent_gap or bad_spec: the frozen text is followed. "patch" is done in this branch.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the row test's label held backticks: bash ran `` `· $hc` `` ("·: command not found" on stderr) and dropped the words (blind) | low | patch | the label says the mark in words; the stderr of the run is clean |
| a group's ghost dragged to the pinned row or the header line is inserted above the dashboard's line (edge) | medium | patch | `pin::below` clamps the pointer row in `ghost/group.rs` (place and screen); `pinned.rs` checks the dashboard stays on line 2 and the ghost is the next line, from rows 1, 2 and 3 |
| a tab taken over a spot and let go on the pinned row keeps that spot, so the release moves it (edge) | low | patch | the behaviour is the one over any blank row (the ghost stays where it last stood); README and the test name say so, `pinned.rs` has the case over a spot |
| the `Spot::After`/source guards of `drag/tab.rs` have no test of their own, `unpin` hides them (blind) | low | patch | `drop` is called directly in `pin/tests.rs` for the dashboard as source and as `After` target, and an ordinary drop still sends |
| nothing tests Default folded with the dashboard (blind) | low | patch | `pin/tests.rs` folds Default: the pinned row stays |
| `@dash` other than `1` is a dashboard for tmux's formats and not for the sidebar (edge) | low | patch | `!is_empty() && != "0"` |
| `agents/rows.rs` says `@claude_waits` is the last of FIELDS (edge, gap) | low | patch | the comment says `@dash` follows it |
| README's Files table has no entry for the new files (blind) | low | patch | `draw/pin.rs`, `draw/pin/tests.rs`, `ghost/tests/pinned.rs` in the `src/*.rs` row |
| the blank line before the first group and after a lone pinned row comes from `lines.len() > 1` with nothing saying so (blind) | low | patch | `draw/pin.rs`'s header says it (draw.rs cannot grow) |
| `tabrail-dash-test` line 48 "two rows called dashboard" does not tell the pinned row from the tab (blind) | low | patch | it counts one `▦ dashboard` row too |
| new `pinned.rs` assertions carry the fixture's names (blind) | low | patch | the group names are read off the frame, the comment says "the last of the tabs"; the TREE fixture itself is older than this story |
| test names (`..._s_all_of_them`, "from the row or under it" over rows 1 to 3) (blind) | low | patch | renamed |
| `ghost/tests.rs` mod declarations merged to one line (blind) | low | reject | the file is at 99 lines with one more `mod`; single-spaced, the neighbours not otherwise touched |
| the row shows `tab.name`, not a constant `dashboard`; a renamed or auto-renamed window shows its name (blind, edge) | low | reject | the window's name is what every row shows and what Close asks about; tabrail-dash names it `dashboard`; documented in `pin.rs` |
| a second `@dash` window would be a second row (edge) | low | reject | `ensure` closes a second dashboard; hiding one would leave a window drawn nowhere; documented in `pin.rs` |
| `unpin` scans the tabs per row on every drag frame (blind) | low | reject | rows × tabs of a screen, a drag frame only; an early return adds a line for nothing measurable |
| `plain()` is the sixth private copy; the width boundary at 3 or 4 is untested (blind) | low | reject | the helpers are private to their modules throughout; at under 4 columns no row of the sidebar is usable |
| `Tab.group == ""` is an in-band sentinel read by `agents/rows.rs`, `level.rs`, `home` (blind) | low | reject | each reader is guarded upstream (no Claude state, `unpin`, no source) and tested through `pin/tests.rs` and `pinned.rs`; `model.rs` documents it |
| no perf evidence yet (blind) | medium | patch | the 75-tab perf test, base against head, is in the PR |
