---
title: 'A dashboard tab that opens and returns with one key'
type: 'feature'
created: '2026-12-16'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Nothing gathers agents, CI and the host on one page, and every place that counts a tab's panes (the close-empty-tab rule, Alt+0, the todo corner, resurrect) assumes tabs the user made (SPEC CAP-1).

**Approach:** A key from any tab opens the session's one dashboard tab (named `dashboard`, window option `@dash`) with the sidebar and three placeholder panels laid out as dashboard-layout.md shows (later stories fill them); the key again returns to the tab left. The tab is rebuilt once after `tabrail-tmux restart` and a resurrect restore.

## Boundaries & Constraints

**Always:**
- One dashboard per session. Panels are the tab's own panes (no pane flag): `reap` keeps the tab while one lives; Alt+0 never counts them (they run no `claude`). Listed in Default (folder outside every group's).
- No todo corner in this tab: `tabrail-corner ensure` and the `$CORNER` format in tabrail.tmux skip a window with `@dash`; every other tab keeps its corner. The reader bar and its slot, the sidebar and `@sidebar_width` behave as in any tab.
- Nothing is added to a tab switch: a key binding, no hook that runs on every switch; a new hook is guarded by a format (AGENTS.md).
- `@dash` goes into AGENTS.md's option list; README gets the bullet and a Files row; files under 100 lines (`tabrail-tmux` is at 100: a new file).
- Tests on throwaway servers only, one at a time.

**Never:** a second dashboard; panel content (stories 2 to 5); a stray tiled pane after a restore; the user's tmux.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| First press | key in tab 3 | dashboard created and shown: sidebar, 3 panels, slot | `new-window` fails: a message, nothing half made |
| Second press | key in dashboard | tab 3 shown again | tab gone: the last window before it |
| Ten presses | key | still one dashboard window | N/A |
| Panels exit | all 3 panes closed | `reap` closes the tab | N/A |
| Todo item open | corners on | dashboard has none, other tabs do | N/A |
| Restart | `tabrail-tmux restart` | one dashboard, panels renewed | N/A |
| Restore | resurrect save, kill-server, restore | one dashboard, panels rebuilt, none tiled | a second one found: the extra closes |

</frozen-after-approval>

## Code Map

- `tabrail.tmux` (109) -- hooks and `$CORNER`; source the new key file here. `tabrail-mouse.tmux` is sourced the same way.
- `tabrail-tmux` (100) -- `ensure` (sidebar, group by folder, slots, corner), `restart`, `reap` (flags `@sidebar@reader@reader_slot@corner`), `close`. It is at 100 lines: the call to `tabrail-dash` replaces a line or the calls move into `tabrail-dash`.
- `tabrail-corner` (99) -- `ensure` gets the `@dash` skip; spec-memory story 7 (`lde/corner-binary`, done, unmerged) moves that logic into the binary: put the skip where `ensure` lives when this lands. `tabrail-jump` (35) -- Alt+0 content-pane rule.
- `tabrail-resurrect.tmux`, `tabrail-groups-keep` -- resurrect saves no user options; `@group` rides a file.
- `src/model.rs` -- a tab's content pane, first or active; the dashboard's panels are such panes, so its sidebar row reads `dashboard`.
- `test/tabrail-test-lib`, `test/tabrail-ensure-test`, `test/tabrail-restore-test`, `test/tabrail-jump-test`, `test/tabrail-corner-test`.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-dash` (new) -- `toggle`, `ensure`, `restart`; the key in a new `tabrail-dash.tmux`, sourced by `tabrail.tmux`.
- [ ] `tabrail-corner`, `tabrail.tmux` -- skip `@dash` windows.
- [ ] `tabrail-tmux` -- `ensure` and `restart` call `tabrail-dash`.
- [ ] `test/tabrail-dash-test` (new) -- the matrix rows on a throwaway server.
- [ ] `README.md`, `AGENTS.md` -- bullet, Files row, option name.

**Acceptance Criteria:**
- Given three tabs, when the key is pressed in tab 3 and again, then the dashboard shows with its three panels and tab 3 shows again; ten presses leave one dashboard.
- Given an open todo item, then the dashboard has no `@corner` pane and tabs 1 to 3 do.
- Given `tabrail-tmux restart` and a resurrect restore, then one dashboard exists and none of its panes is tiled stray.
- Given the tests listed under Verification, run one at a time, then all pass.

## Design Notes

The key can be one `if -F "#{@dash}" "last-window" "select-window -t dashboard"` away from `tabrail-dash toggle`; `last-window` is what returns to the tab left. After a restore the window is known by its name and its panels' commands, or by a file like `tabrail-groups-keep`'s: choose before writing code.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- `./test/tabrail-dash-test`, `tabrail-ensure-test`, `tabrail-jump-test`, `tabrail-corner-test`, `tabrail-reader-test`, `tabrail-restore-test`, one at a time -- expected: no FAIL.
