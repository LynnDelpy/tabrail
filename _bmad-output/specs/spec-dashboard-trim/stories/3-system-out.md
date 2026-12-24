---
title: 'btop out of the dashboard'
type: 'feature'
created: '2026-12-23'
status: 'done'
baseline_commit: '3fd9d49'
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
- [x] The code, the hook, the old-dashboard and old-save paths, the tests above updated or deleted, README, AGENTS.md, CHANGELOG with the `Check:` bullet (after go-live: close the dashboard tab, open it with Alt+v: five panels, no btop, Alt+e walks five).

**Acceptance Criteria:**
- Given the matrix, then each row as written, with `window_layout` checks for the invariant and a `ps` check that no `btop` or `tabrail-dash-system` runs under the test server.
- Given `git grep -n -i btop`, then only the CHANGELOG, the specs and a note on the old-dashboard path remain.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`; every `test/*-test`, one at a time, her groups hash unchanged around each (the dashboard tests are long); `DASH=1 tabrail-perf-test 5 75` ABBA against main: no regression, the hidden panels' memory one panel fewer.

## Implementation Notes

- **The change:** `tabrail-dash` (five `PANELS`, no `wake`, `restart` retires an old system pane), `tabrail-dash-build` (`bottom`, `widths`, `size`, `build`), `tabrail-dash-grow` (`dflt`, `fill`, `shrink`, `grow`: SW is an ignored slot written 0), `tabrail-dash-keep` (`retire`, `load` drops a system entry), `tabrail-dash.tmux` (the btop swap and its `WRONG` format gone, `session-window-changed[51]` unset and the page's shrink on a return in `[52]`), `tabrail-mouse.tmux` (the three press bindings lose their `system` branch), comments in `tabrail-dash-go`, `-panel`, `tabrail-keys.tmux`, `src/backup.rs`, `src/conn/detail.rs`, a fixture name in `src/draw/pin/tests.rs` and `src/model/tests.rs`; deleted: `tabrail-dash-system`, `test/tabrail-dash-system-test`, `-test-edge`, `test/tabrail-btop-stub`; `test/tabrail-test-lib` keeps its `$T/stub` folder on PATH and no longer fills it. Tests: the dashboard family updated (counts, orders, widths, sweeps: nothing weakened), `test/tabrail-dash-old-test` new. README (the dashboard, backup, arrows, grow paragraphs, the file table), AGENTS.md (the `@dash_panel` values, `SW`, the `TOLD` rule kept and worded for any program that acts on every key, the pitfalls), CHANGELOG with a `Check:` bullet.
- **The layout, measured on throwaway servers** (window: connections / backup): 160: 66 / 66; 231: 102 / 101; 200x60: 86 / 86; 136: 54 / 54; 100: 36 / 36; 80: 24 / 28; 70: 21 / 21 (halves: under 49 columns neither has its floor). `bottom` is 35% of the page's rows capped at the page less 9 (so the top row keeps 8): 16 of 46, 21 of 60. `widths` is half of what the one border leaves, backup 30 at least, connections 24 at least (backup then gives way down to 24). The `+1` that `size` added for the three-panel row is gone: backup is the last child now, and tmux's scaling gives it exactly `widths` (checked at 13 widths and 7 heights).
- **What happens to her dashboard tab:** until `tabrail-tmux restart` an open six-pane dashboard works as before, but a grow or an arrow on it sizes the sixth pane by what tmux leaves it, and after a pull and before the restart a tab switch can make the old `[51]` hook respawn the deleted `tabrail-dash-system`: that pane then exits (remain-on-exit is off in vmConfig) and closes. `tabrail-tmux restart` closes the old pane (`retire`: the layout given back first if it had the page, the keyboard moved to backup if it had it), renews and tells the five, and backup takes the closed pane's columns; connections keeps its old width. Close the dashboard tab and open it with Alt+v and the bottom row is half and half. A restore of a save made with six panels respawns five and closes the system line's restored shell. The hooks of a running server change only when tmux.conf is loaded again; the old `[51]` stays harmless until then.
- **Read the spec one way (deviations from the frozen text):** (1) the hook is not only unset: `session-window-changed[51]` also carried the page's shrink on a return, which stays, in `[52]`; sourcing the file twice over a server with an old `[51]` leaves none and one `[52]`. (2) The story's "a pane tagged `system` is closed there" for `ensure` is `restart` and `load`: `ensure` closes a session's second dashboard only. (3) A `@dash_big` with a width in the SW slot (an older build) gives the defaults for the bottom row's height and backup's width as well, not only for the system slot: its bottom row was three panels. (4) `size` lost the 24-row compensation for the system panel: the bottom row is 35% of the window's rows when the panels are made, before the reader's rows come out; `dflt` uses the settled page, so in windows of about 10 to 20 rows the top row ends under 8 (the basis of the old code too). (5) `tabrail-dash-conn-test` and the conn and system windows of 231 and 200 columns are gone: connections has 66 columns at the default window. (6) The press bindings send every dashboard panel `select-pane` and the press alike.
- **Limits:** the grow and arrows of an open six-pane dashboard before the restart (above); the bottom row is not re-fitted by `restart` or `load`, only by closing and opening the dashboard; a hand-driven `load` (a stand-in restore pid and a saved file) is the test of a save with six panels, not a real resurrect restore of six; vmConfig's menu entry `n` is not in this repository; the tmux version's `show-hooks -gw` and `list-keys` one-line formats are what the tests read.
- **File sizes:** every file this story adds or changes is within 100 lines but `test/tabrail-test-lib`, which was 109 lines before and is 109 after a one-line edit (the stand-in's folder stays, its copy of a stub goes): not split here.
- **vmConfig (read, not changed):** `grep -rn 'tabrail-dash-system\|btop' ~/Dev/vmConfig` finds `setup.md:130`, a package list that names btop among the tools to install: nothing to change, nothing there depends on the panel.
- **Verification:** `cargo test` 502 + 7; the whole shell suite, one test at a time with her groups hash `d42e44bd9c47` unchanged around each: 55 tests, no FAIL (on the first commit of this story, 1473f62); after the review fixes (`retire`, the tests) `tabrail-dash-old-test` 9, `-backup-test` 41, `-dash-test` 35 and `-grow-test` 69 were run, and so, on the final head, every other test that calls a restart: `args-test` 11, `corner-test` 56, `dash-arrows-test` 32, `dash-conn-test` 65, `hist-test` 12, `hub-test` 11, `reader-test` 34, `slot-test` 33, `split-restore-test` 9, `dash-backup-test` 41, all no FAIL, her groups hash unchanged around each; `git grep -n -i btop -- . ':(exclude)_bmad-output' ':(exclude)CHANGELOG.md'` leaves `tabrail-dash` (1: the note on the old-dashboard path), `test/tabrail-dash-old-test` (5: the stand-in's name, the process pattern, the control that proves the check sees one) and `test/tabrail-dash-test` (1: the process check): the criterion that no `btop` process runs needs the tests to name it, so test files count with the note, and the pattern is not disguised; no `btop` or `tabrail-dash-system` process under the server in the tests that open a dashboard (the check is proved to see one first); `DASH=1 tabrail-perf-test 5 75` (the dashboard open, its page hidden), head, the release tip 3fd9d49, the tip, head (ABBA, one run at a time, the machine busy: load 1.3 to 6): switch 38 and 33 ms against 40 and 29, max 102 and 56 against 107 and 50, idle 0.70 and 0.73% against 0.72 and 0.75%, a hook call 13.5 and 16.1 ms against 16.4 and 12.5, PSS 53.6 and 53.5 MiB against 53.8 and 53.8 (the hidden system panel's `sleep` is gone; the hidden panels' own memory lines are the same five), no regression through the noise. The story says ABBA against main; the baseline is the release tip 3fd9d49 (main is 6e9e534), which isolates this story's change and is the deviation. Not run: mutation runs of my own.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `restart` closed an old system pane that had the page: the others stayed a cell wide and a row high, no `@dash_big` left to give it back (blind, edge: medium) | medium | patch | `retire` gives the layout back first; `test/tabrail-dash-old-test` squeezes the dashboard as an older build did and checks the top row, the bar and the sidebar after |
| the closed pane had the keyboard: tmux gave it to the sidebar (edge: low) | low | patch | `retire` selects backup first; a check |
| heights: 35% and the floor of 8 were pinned at one height (gap: medium) | medium | patch | a sweep of windows 160 wide and 10 to 100 rows high: the bottom row exactly the rule, both panels one height, the top row 8 or more |
| narrow pages: 49 to 60 columns pinned only as sums (gap: medium) | medium | patch | widths 76 and 86 added: backup the page less 25 up to 30, connections 24 |
| nothing proved the process check sees btop; it ran only in one test (gap: medium) | medium | patch | a stand-in named btop is found then gone; the check is in the core dashboard test too |
| the press bindings' check had no positive control (gap: medium) | medium | patch | three bindings found, each with `send-keys -M`, none naming a panel |
| `load` with the system line last could not show the deferred close; reader bar and sidebar unchecked after restart and load (gap: medium) | medium | patch | the old pane swapped into the middle of the indices before the save; the reader bar's size, the sidebar's and the other tabs' checked after both |
| the old hook was never shown to exist before sourcing (gap: low) | low | patch | the check asserts one `[51]` before and none after |
| the backup keys test could start before its five rows were there (a flake seen once) | low | patch | the test waits for the rows first |
| the backup panel's docs still said 30 columns (gap: low) | low | patch | README and AGENTS.md say what the panel shows where it has room |
| the CHANGELOG go-live left out that a reload brings the new hook (edge, gap: low) | low | patch | said, and that the old one is harmless until then |
| grow or arrows on an old six-pane dashboard before the restart size the sixth pane by what tmux leaves (blind, edge: low) | low | document | notes and README; closed by the restart |
| `restart` and `load` do not re-fit the bottom row (edge: low) | low | document | notes; close and open |
| windows of 10 to 20 rows: the top row under 8 after the reader's rows (edge: low) | low | document | the old basis; notes |
| a real resurrect restore of six panels is not built (gap: medium) | medium | document | `load` is driven by hand with a stand-in restore pid; notes |
| the story's "`ensure` closes the pane" (edge: low) | low | document | `restart` and `load` do; notes |
| the pre-existing race between the sidebar's `ensure` and the one `display` in `build` (edge: low) | low | reject | not this story's, as before |
| a scaled `shrink` can leave backup at 29 where its 30 fits, the guard protecting connections' 24 only (blind: low) | low | document | the saved width scaled to a smaller page; one clamp would end it, not built |
| a click on a not-yet-retired old pane now gets the press (edge: low) | low | document | transient until the restart; notes |
| `↑` from backup accepted three panels; `↓` from CI rests on 22 cells against 21 (gap: low) | low | patch / document | `↑` is pinned to git (43 cells against CI's 21 here); the `↓` check names its cells |
| the sidebar, bar and other-tabs invariants are checked while grown for CI and git, the end layout for agents, connections and backup; focus out of an old system pane (to agents) has no test (gap: low) | low | document | notes |
