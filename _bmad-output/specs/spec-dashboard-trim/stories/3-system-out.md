---
title: 'btop out of the dashboard'
type: 'feature'
created: '2026-12-23'
status: 'ready-for-dev'
baseline_commit: ''
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/trim-layout.md'
  - '{project-root}/_bmad-output/specs/spec-backup-panel/stories/1-backup-panel.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The dashboard's bottom row has btop beside connections and backup. Lynn does not want it, and in a window under about 165 columns it only says "too small" (SPEC CAP-3).

**Approach:** Remove the `system` panel and everything that exists for it. A fresh dashboard is agents, CI, git over connections and backup (`trim-layout.md`): the top row as before; the bottom row connections and backup, half the page's width each (connections 24 columns at least, backup 30 at least, 24 where the page is narrower, as now), 35% of the page's rows (the old floors stay: the top row never under 8). `widths` in `tabrail-dash-build` returns what that needs; `dflt`, `shrink`, `grow` and `fill` in `tabrail-dash-grow` know a two-panel bottom row. Focus order (`PANELS`, Alt+e, the menu's `n`): agents, CI, git, connections, backup.

## Boundaries & Constraints

**Always:**
- The story's Code Map lists the places; `git grep -n -i -E 'btop|dash-system|system'` over the repo (README, AGENTS.md and the tests included) finds the rest. Update every six-panel, focus-order, width and sweep check (counts, orders, the 231-column windows of the conn and backup tests): never weaken one.
- `@dash_big` keeps its positional fields: the system width stays as an ignored slot (written 0), so a value saved or grown by an older build still parses and `shrink` falls back to the defaults for what it cannot use.
- `tabrail-dash.tmux` unsets the old `session-window-changed[51]` hook (`set-hook -gu`): a running server keeps a hook that a reload no longer sets.
- An open dashboard keeps its btop until it is closed and opened again (as with every earlier panel). `tabrail-tmux restart`, `tabrail-dash restart`, `ensure` and a restore of a save made with six panels (`tabrail-dash-keep`: an entry for a panel that is no longer one) neither respawn btop nor fail: a pane tagged `system` is closed there, and the others keep working with what the layout then has. After Lynn's go-live (pull, build, restart, close and open the dashboard) no `btop` process runs under any dashboard.
- The sidebar's width, the reader bar and every other tab's `window_layout` never change (the invariant of spec-dashboard story 10); `resize-pane -x` on a pane as wide as its split climbs to the sidebar's (AGENTS.md): `fill` and `shrink` take `-y` alone where a row mate is closed.
- `tabrail-dash-system`, `test/tabrail-dash-system-test`, `-test-edge` and `test/tabrail-btop-stub` go; nothing else may need the stub (`test/tabrail-chat-fake` and `test/tabrail-test-lib` name btop: read them).
- README and AGENTS.md lose their system-panel text (the `@dash_panel` values, `TOLD`, the `exec sleep infinity` paragraph, `wake`); `dashboard-layout.md` of spec-dashboard is not rewritten: a note in this spec's memlog says it is superseded. CHANGELOG with a `Check:` bullet. Synthetic names only.

**Never:** `tabrail-tmux restart` or any command against her tmux from a build or a test; touching vmConfig (read it, `grep -rn 'tabrail-dash-system\|btop' ~/Dev/vmConfig`, and report what names btop: a change there is a PR of its own after this one is live on her checkout).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Fresh | 160, 231 and 80 to 231 columns | five panels; bottom row connections and backup, each 24 or 30 columns at least, together the page less one border; no `btop` | N/A |
| Heights | a 46-row window | bottom row about 35% of the page's rows, top row at least 8 | N/A |
| Focus | Alt+e five times | agents, CI, git, connections, backup, agents | N/A |
| Arrows | `←` `→` in the bottom row, `↑` `↓` | the neighbour by geometry as before | N/A |
| Grow | each of the five grown and back | the layout back exactly (`window_layout`), sidebar, bar and other tabs untouched | N/A |
| Old value | `@dash_big` of seven fields from an older build | the way back falls back to the defaults for the system slot | N/A |
| Old dashboard | a dashboard open with btop, then `tabrail-tmux restart` | no new btop, no error; closed and reopened: five panels | N/A |
| Old save | a resurrect save with six panels | restored without btop, no error | a `system` entry is dropped |
| Hook | `tabrail-dash.tmux` sourced twice | no `session-window-changed[51]` | N/A |

</frozen-after-approval>

## Code Map

Files naming the system panel or btop (counts of lines from a grep; read each): `tabrail-dash` (7: `PANELS`, `prog`, `wake`, `TOLD` note), `tabrail-dash-build` (9: `widths`, `size`, `build`, the comments), `tabrail-dash-grow` (8: `dflt`, `fill`, `shrink`, `grow`), `tabrail-dash.tmux` (5: the hook `session-window-changed[51]` that swaps btop in and out), `tabrail-mouse.tmux` (5: the system exclusion of the press binding), `tabrail-dash-go` and `tabrail-dash-panel` and `tabrail-keys.tmux` (1 each), `tabrail-dash-keep` (the saved indices: read), `tabrail-dash-system` (the program: delete), `src/draw/pin/tests.rs`, `src/model/tests.rs`, `src/conn/detail.rs` and `src/backup.rs` (comments or fixtures that name it), README (29), AGENTS.md (7). Tests: `test/tabrail-dash-system-test` (46), `-test-edge` (15) and `test/tabrail-btop-stub` (delete); update `tabrail-dash-grow-test-more` (16), `-grow-test-edge` (13), `-grow-test-conn` (5), `-grow-test`, `tabrail-dash-arrows-test` (12), `tabrail-dash-backup-test-keys` (10: the width sweep), `-backup-test`, `tabrail-dash-test-restore` (5), `tabrail-dash-test-keys`, `-test`, `-test-edge`, `tabrail-dash-row-test`, `tabrail-dash-conn-test` and its 231-column window, `test/tabrail-test-lib`, `test/tabrail-chat-fake`.

## Tasks & Acceptance

**Execution:**
- [ ] The code, the hook, the old-dashboard and old-save paths, the tests above updated or deleted, README, AGENTS.md, CHANGELOG with the `Check:` bullet (after go-live: close the dashboard tab, open it with Alt+v: five panels, no btop, Alt+e walks five).

**Acceptance Criteria:**
- Given the matrix, then each row as written, with `window_layout` checks for the invariant and a `ps` check that no `btop` or `tabrail-dash-system` runs under the test server.
- Given `git grep -n -i btop`, then only the CHANGELOG, the specs and a note on the old-dashboard path remain.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`; every `test/*-test`, one at a time, her groups hash unchanged around each (the dashboard tests are long); `DASH=1 tabrail-perf-test 5 75` ABBA against main: no regression, the hidden panels' memory one panel fewer.
