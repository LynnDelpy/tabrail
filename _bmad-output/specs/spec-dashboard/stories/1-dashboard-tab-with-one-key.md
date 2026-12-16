---
title: 'A dashboard tab that opens and returns with one key'
type: 'feature'
created: '2026-12-16'
status: 'done'
baseline_commit: 'f033c033c3246d500a3e4b5685ad7cc8ea443950'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

## Question for Lynn

The keys are mine to pick and yours to change: **Alt+v** opens the dashboard and goes back, **Alt+e** moves the keyboard
to the next panel (both root keys, in `tabrail-dash.tmux`). Your `prefix` is `None` (Ctrl+Space opens the menu), so a
prefix-table key would not be reachable for you; Alt+v and Alt+e are two of the few Alt letters your zsh leaves
alone (`bindkey -L`: a b c d f g h j k l m n p q s t u w x y z are bound). Do you want other keys, or a
Ctrl+Space entry for the dashboard in `~/Dev/vmConfig/tmux-menu.conf` too (a vmConfig change, not made here)?

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Nothing gathers agents, CI and the host on one page, and every place that counts a tab's panes (the close-empty-tab rule, Alt+0, the todo corner, resurrect) assumes tabs the user made (SPEC CAP-1, CAP-6).

**Approach:** A key from any tab opens the session's one dashboard tab (named `dashboard`, window option `@dash`) with the sidebar and three placeholder panels laid out as dashboard-layout.md shows (later stories fill them) and the keyboard in the agents panel; the key again returns to the tab left. A focus key moves the keyboard to the next panel (agents, CI, system, agents), also out of a program that swallows every key. A panel is told it holds or lost the keyboard by a hook plus `send-keys` of a documented key pair, so later panels can show their `❯`. The tab is rebuilt once after `tabrail-tmux restart` and a resurrect restore.

## Boundaries & Constraints

**Always:**
- One dashboard per session. Panels are the tab's own panes (no pane flag): `reap` keeps the tab while one lives; Alt+0 never counts them (they run no `claude`). Listed in Default (folder outside every group's).
- No todo corner in this tab: `tabrail-corner ensure` and the `$CORNER` format in tabrail.tmux skip a window with `@dash`; every other tab keeps its corner. The reader bar and its slot, the sidebar and `@sidebar_width` behave as in any tab.
- Keys: the open key and the focus key are free in tmux's own table, tabrail's (`M`, `t`, `&`, `Space`, root `M-0`), Lynn's config (`~/Dev/vmConfig/tmux.conf`: root `M-1` to `M-9`) and her plugins. The focus key is a prefix-table key or an unbound `M-` key, guarded by `#{@dash}`: never a bare Tab or arrow in the root table (a format on every keypress in every shell).
- The panel is told by a hook (`window-pane-changed`) and `send-keys`, as the corner is with C-g and C-n: `focus-events` is not ours. A guarded format costs a switch between other tabs nothing; any `run-shell` in a hook is behind a format (AGENTS.md).
- `@dash` goes into AGENTS.md's option list; README gets the bullet, the keys and a Files row; files under 100 lines (`tabrail-tmux` is at 100: a new file); CHANGELOG.md gets one user-side line.
- Tests on throwaway servers only, one at a time, keys by `send-keys` with no mouse event.

**Never:** a second dashboard; panel content (stories 2 to 5); a stray tiled pane after a restore; the user's tmux.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| First press | open key in tab 3 | dashboard created and shown: sidebar, 3 panels, slot; keyboard in the agents panel | `new-window` fails: a message, nothing half made |
| Second press | open key in dashboard | tab 3 shown again | tab gone: the last window before it |
| Ten presses | open key | still one dashboard window | N/A |
| Focus | focus key three times | agents, CI, system, agents | N/A |
| From a key swallower | focus key while a stand-in program reads every key | the keyboard leaves it | N/A |
| Told | a panel gains or loses the keyboard | it receives the documented key | a panel that does not read it: ignored |
| Focus key elsewhere | in a work tab | what it did before (nothing, or tmux's) | N/A |
| Panels exit | all 3 panes closed | `reap` closes the tab | N/A |
| Todo item open | corners on | dashboard has none, other tabs do | N/A |
| Restart | `tabrail-tmux restart` | one dashboard, panels renewed | N/A |
| Restore | resurrect save, kill-server, restore | one dashboard, panels rebuilt, none tiled | a second one found: the extra closes |

</frozen-after-approval>

## Code Map

- `tabrail.tmux` (109) -- hooks and `$CORNER`; source the new key file here. `tabrail-mouse.tmux` is sourced the same way; `window-pane-changed[50]` is how a corner is told to grow.
- `tabrail-tmux` (100) -- `ensure` (sidebar, group by folder, slots, corner), `restart`, `reap` (flags `@sidebar@reader@reader_slot@corner`), `close`. It is at 100 lines: the call to `tabrail-dash` replaces a line or the calls move into `tabrail-dash`.
- `tabrail-corner` (99) -- `ensure` gets the `@dash` skip; PR #76 (`lde/corner-binary`, spec-memory story 7, open) moves that logic into the binary: if it lands first, put the skip where `ensure` then lives, and expect a merge conflict in `tabrail-corner` and `tabrail.tmux`. `tabrail-corner-keys`, `tabrail-corner-big` -- the pattern for a pane told to grow and shrink. `tabrail-jump` (35) -- Alt+0 content-pane rule.
- `tabrail-resurrect.tmux`, `tabrail-groups-keep` -- resurrect saves no user options; `@group` rides a file.
- `src/model.rs` -- a tab's content pane, first or active; the dashboard's panels are such panes, so its sidebar row reads `dashboard`.
- `test/tabrail-test-lib`, `test/tabrail-ensure-test`, `test/tabrail-restore-test`, `test/tabrail-jump-test`, `test/tabrail-corner-test`.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-dash` (new) -- `toggle`, `focus`, `ensure`, `restart`; the keys and the hook in a new `tabrail-dash.tmux`, sourced by `tabrail.tmux`.
- [x] `tabrail-corner`, `tabrail.tmux` -- skip `@dash` windows.
- [x] `tabrail-tmux` -- `ensure` and `restart` call `tabrail-dash`.
- [x] `test/tabrail-dash-test` (new) -- the matrix rows on a throwaway server, keys only.
- [x] `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given three tabs and no mouse event, when the open key is pressed in tab 3 and again, then the dashboard shows with its three panels and the keyboard in the agents panel, and tab 3 shows again; ten presses leave one dashboard.
- Given the focus key pressed three times, then `pane_active` moves agents, CI, system, agents, also from a stand-in that reads every key, and each panel is told by the documented key.
- Given an open todo item, then the dashboard has no `@corner` pane and tabs 1 to 3 do.
- Given `tabrail-tmux restart` and a resurrect restore, then one dashboard exists and none of its panes is a tiled stray.
- Given the tests under Verification, run one at a time, then all pass.

## Design Notes

The open key can be one `if -F "#{@dash}" "last-window" "select-window -t dashboard"` away from `tabrail-dash toggle`; `last-window` is what returns to the tab left. After a restore the window is known by its name and its panels' commands, or by a file like `tabrail-groups-keep`'s: choose before writing code. Lynn's real tmux config is `~/Dev/vmConfig/tmux.conf` (`~/.tmux.conf` links to it). Check a key against tmux's table on a throwaway server: `tmux -L k -f /dev/null list-keys -T prefix`.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- `./test/tabrail-dash-test`, `tabrail-ensure-test`, `tabrail-jump-test`, `tabrail-corner-test`, `tabrail-reader-test`, `tabrail-restore-test`, one at a time -- expected: no FAIL.

## Implementation Notes

- **Keys:** root `M-v` (open, back) and `M-e` (focus), both in `tabrail-dash.tmux`, not the prefix table the layout
  sketch proposes: Lynn's `prefix` is `None`, so a prefix key is unreachable for her and a test on the lib's default
  prefix would pass anyway (the test sets `prefix None`). Her zsh binds most Alt letters (`bindkey -L`); v and e are
  free. The focus key's else branch is `send-keys M-e`, so a work tab gets the key as before. The question for her
  is at the top.
- **Open key:** the way back is tmux's (`last-window`, else `previous-window` when the last window is gone), the way
  there one `run-shell` without `-b` (as Alt+0 does: quick presses queue in order) and a `flock`, so ten presses
  make one dashboard. The dashboard is found by `list-windows -f '#{@dash}'`, never by name.
- **`@dash` is set in the same command list as `new-window`** (a `;` list: `new-window` without `-d` makes the new window
  the target of what follows), so the hooks it fires see it: `after-new-window`'s `tabrail-tmux ensure` and the corner's.
  `tabrail-corner`'s `FACTS` gets a `d` flag and `PICK` makes no corner there and closes one that lands there.
- **Restore:** decided against the title and the window name. Resurrect restores a pane's title, but the restored
  shell's prompt overwrites it at once (a first try by title found nothing), and a tab in a folder called `dashboard`
  has the name too. `tabrail-dash save` and `load` keep a file of session name, window index and pane index per panel
  (as `tabrail-groups-keep` keeps groups), chained into the two resurrect hooks in `tabrail-resurrect.tmux`; `load`
  respawns only plain panes in place. Resurrect hooks set by hand are left alone, then a restored page is an ordinary
  tab and the key makes a fresh one.
- **Told:** `window-pane-changed[51]` sends ESC [ I / ESC [ O (`send-keys -H`) to every pane with `@dash_told` in a
  window with `@dash`; any other tab pays one format. btop (story 3) unsets `@dash_told`: it acts on every key.
  The placeholders (`tabrail-dash-panel`) show `❯` and the last key they were told.
- **Resurrect hooks:** `tabrail-resurrect.tmux` sets a hook only if it is empty, so a running server that loaded the old file keeps the old
  save and restore hooks; exactly the values the file set before are replaced (a hand-set one, a chain naming groups-keep too, stays). The test sets the old
  strings and sources the file again.
- **When told:** only when the active pane changes inside the dashboard, not when its tab is entered or left (a panel reads "holds the keyboard"
  as "is the window's active pane", and asks tmux once when it starts); story 2's panel should lean on that, not on a tab-switch hook.
- **Left for the next stories:** panel content (2 to 5); a Ctrl+Space menu entry in `~/Dev/vmConfig/tmux-menu.conf`
  (a vmConfig change, the question above); the three bash placeholders cost a bash each until stories 2 to 4
  replace them.

## Review Triage Log

Three layers (blind, edge-case, verification-gap), 33 findings, grouped by root cause; "patch" is done in this branch.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| dash-test 104 lines, tabrail.tmux 112 | low | patch | test split into `-keys`, `-edge`, `-restore`; `tabrail.tmux` was 109 (the spec's own figure) |
| resurrect hook replaced when it merely names groups-keep | medium | patch | now only the exact earlier values are replaced; a hand-set chain stays (test) |
| `load` respawns by saved indices alone, kills a live pane on a restore into a running server or a stale file | high | patch | only while `@tabrail_restore` names a live restore.sh, and only a plain pane younger than it |
| `set -wo @group` without `-q` | low | patch | `-woq` |
| `tag` hard-codes `@dash_told` for system, undone by restart or restore | medium | patch | `TOLD` table in `tabrail-dash`, one place for story 3 |
| panels told ESC [ O repeatedly | low | patch (doc) | documented as a state in README, AGENTS, `tabrail-dash.tmux` |
| layout doc and SPEC.md say "prefix table" | low | reject | the fix edits the spec (orchestrator's files); the PR body says so |
| `ensure` forks, locks and lists on every `tabrail-tmux ensure`; a lost lock gives no message | low | patch | lists first, locks only when there is a second dashboard; `toggle` says "busy" |
| key claim unchecked, no override option | low | patch (comment), override rejected | comment says only what was checked; keys stay in `tabrail-dash.tmux` (a PR to change) |
| test gaps: open from tab 1, `tabrail-tmux ensure` wiring, open with the list non-empty, two sessions, split failing | medium | patch | all five added (`-edge`, main test); fixed sleeps and the vmConfig read are the other tests' too, left |
| comment on `exit 0` | low | patch | fixed; CHANGELOG Go-live and Migration lines are the orchestrator's: noted in the PR |
| `focus` stops at a missing panel | low | patch | next panel that is still there |
| `kill-window` of a dashboard the reader followed in kills the reader | medium | patch | `tabrail-tmux close` (reader away first) on the failure path and in `ensure` |
| open on an existing dashboard keeps CI's keyboard | low | patch | selects the agents panel again (test) |
| degraded dashboard (a panel quit) stays degraded | low | reject | not in the spec: the tab closes with its last panel |
| Alt+v swallowed from less/emacs | low | reject | the open key must work in any tab (spec); in the question for Lynn |
| agents panel shows `❯` while hidden | low | reject | not visible; told on pane changes only (noted above) |
