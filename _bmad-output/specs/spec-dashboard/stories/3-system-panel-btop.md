---
title: 'The system panel runs btop only while the page is shown'
type: 'feature'
created: '2026-12-16'
status: 'done'
baseline_commit: 'd52456a5eea8c9d181d26a75916823649eb9b48d'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The host's CPU, memory and busiest processes sit in a btop tab of their own; a btop left running in a hidden tab costs memory (~9 MiB RSS, 0.6 to 1.4% of a core measured) on a VM with 1.4 GiB free and no swap (SPEC CAP-4).

**Approach:** The system pane runs `btop` while the dashboard is shown, and a plain wait while it is not. Leaving the dashboard ends btop; showing it starts btop again; btop quit with its own `q` comes back while the page is shown. btop swallows every key, so the keyboard leaves it only by story 1's tmux focus key, which must work while btop has the keyboard (SPEC CAP-6).

## Boundaries & Constraints

**Always:**
- Hidden page: no btop of that server exists. A switch between other tabs adds no tmux call: a format guards any hook's `run-shell` (AGENTS.md); only a switch to or from the dashboard pays.
- btop itself, its keys and look; its binary from `PATH` (`/sbin/btop`); a missing btop shows one line saying so, never an empty pane.
- The pane keeps no scrollback (spec-memory CAP-1): `scroll-on-clear off`, history cleared as `tabrail-slot` does.
- Tests on throwaway servers; a stand-in `btop` on `PATH` (a script that sleeps and reads every key) for the tests that do not need the real one.

**Never:** an own panel; a btop per tab; killing a btop that is not this server's pane; binding a key btop needs in the root table.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Shown | the dashboard opened | btop in the system pane within 2 s | missing: one dim line |
| Hidden | another tab shown | no btop process of that server | N/A |
| Back | dashboard shown again | btop starts again | N/A |
| Quit | `q` in btop, page shown | btop comes back | pane gone (killed): not rebuilt, as story 1 and 2 decided; `tabrail-tmux restart` renews the page |
| Keyboard in btop | story 1's focus key | the keyboard leaves it, btop keeps running | N/A |
| Switch elsewhere | tab 1 to tab 2 | no added tmux call | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-dash` (story 1) -- the panel panes and the focus key; `tabrail.tmux` -- `session-window-changed[50]` and `after-select-window[50]`, how a hook guards its `run-shell` with a format.
- `tabrail-slot` (33) -- a pane that waits as a plain sleep and drops its history: the pattern for the hidden state.
- `test/tabrail-slot-test`, `test/tabrail-hist-test` -- history and process checks; `test/tabrail-perf-test` -- switch cost.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-dash` -- `show` and `hide` for the system pane, called from a guarded hook; respawn on quit.
- [x] `tabrail.tmux` or `tabrail-dash.tmux` -- the hook, guarded by a format.
- [x] `test/tabrail-dash-system-test` (new) -- the matrix rows, stand-in btop, keys only.
- [x] `README.md`, `CHANGELOG.md` -- the system panel text, one line.

**Acceptance Criteria:**
- Given the page shown, then btop runs in the system pane; given another tab shown, then no btop process of that server exists; shown again, it runs again.
- Given `q` in btop while the page is shown, then btop runs again within 2 s.
- Given the keyboard in a stand-in that reads every key, then the focus key still moves it to the next panel.
- Given three runs of `tabrail-perf-test 5 75` (a single run swings up to 37%), then the median of the switch medians is at most 50 ms, and a switch between two other tabs makes the hook evaluate its format only, no `run-shell`.

## Verification

**Commands:**
- `./test/tabrail-dash-system-test`, `tabrail-slot-test`, `tabrail-hist-test`, one at a time, then `./test/tabrail-perf-test 5 75` -- expected: no FAIL.

## Implementation Notes

- **Process:** implemented inline, not through the step-03 subagent. The three reviewers were read-only subagents: none ran a test; tests ran one
  at a time with the groups file hashed around each.
- **State is the program:** the hook (`session-window-changed[51]`, `tabrail-dash.tmux`) compares each dashboard's system pane's
  `pane_start_command` (`tabrail-dash-system` or `exec sleep infinity`) with its window's `window_active` and respawns the pane when they
  differ. No option holds the state, so a restart, a restore or a hand-made respawn cannot leave it stale. The guard is a format over the dashboards
  (`#{W:#{?#{@dash},#{P:...}}}`) with the swap in `run -C`: no `run-shell`, no process. `tabrail-dash wake` is the same swap in one tmux step
  (`if -F -t PANE '#{window_active}'`) for `build`, `restart` and `load`, so no switch lands between the look and the respawn. The spec's `show` and
  `hide` verbs are these two; there are no such subcommands.
- **`tabrail-dash-system`:** `btop` looped a second apart; missing, or five quits within 3 s each, one dim line on the alternate screen and the wait.
  Hidden, the pane is `exec sleep infinity` (no bash). `scroll-on-clear off` and `clear-history` as `tabrail-slot` does (`tag`, and in the hook).
- **Keyboard:** no `@dash_told` for the system panel (`TOLD` is `agents`, `ci`); Alt+e is a root key, so tmux takes it before btop sees it. The hook
  also unsets a stale `@dash_told` of a pane tagged before the update. btop has no `❯`: deferred.
- **Size (not in the spec):** btop prints "Terminal size too small" below 80x24, and the 45% of a 46-row window is ~18 rows. `build` gives the pane
  45% of the page or enough that 24 rows stay once the reader bar's 4 come out of the page later, but leaves the others 8 (never less than 45%);
  under 10 rows there is no room and the page closes. A grown reader, a terminal resize and a narrow terminal (under ~106 columns) still shrink it:
  deferred. Checked on a real btop (80-row, 46-row, 30-row, 9-row windows).
- **Tests:** a stand-in `btop` (`test/tabrail-btop-stub`, logs the keys it reads) is first on PATH in `tabrail-test-lib` for every test, so no test
  starts her btop; `XDG_CONFIG_HOME` is not moved for all of them (her zsh startup reads it: restored shells hung on hyfetch's first-run prompt); only
  the one real btop of `tabrail-dash-system-test` gets a config dir of its own. Story-1 checks that assumed the placeholder (`told system`, three
  placeholders after a restore, three told panels after a restart) are changed to the new facts.
- **Matrix, Quit row:** the orchestrator corrected its error column on the release branch (66f734f: a killed pane is not rebuilt); `q` is the
  pane's own loop. Merging the release branch, keep its text of that row.
- **Left:** detach with the dashboard current keeps btop running; a killed system pane stays dead; the focus mark; the grown reader and resize cases
  of the size (all in `deferred-work.md`).

## Review Triage Log

Three layers (blind, edge-case, verification-gap), every finding grouped by root cause; "patch" is done in this branch.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `mkdir "$T/bin"` of the lib collides with four tests' own (corner, group-drag, move, tab-drag): "File exists" | medium | patch | the stand-in lives in `$T/stub`; all four ran again |
| the swap's `on` read before the respawn goes stale if a switch lands between (restart, load); `build` fixed it to 1 | medium | patch | `tabrail-dash wake`: the look and the respawn are one `if -F -t` step; `build`, `restart`, `load` call it |
| btop quitting at once (no UTF-8 locale, a bad config) loops a fork a second and fills the scrollback | medium | patch | five quits within 3 s each: one dim line, the wait; the `q` row still comes back in ~1.2 s |
| system pane under btop's 24 rows in short windows, the clamp and `h >= 10` guard untested, a grown reader not counted | medium | patch/defer | tests: 80, 30 and 9 rows; the cap is never under 45% (h of 10 to 12 builds as before); grown reader and resize in deferred-work |
| kill-server check cannot fail: `gone` unasserted, btops found by ancestry only | medium | patch | `check ... 'gone "$k"'`; the hide, restart and real-btop checks assert `ps -p` on the saved pids |
| `clear-history` unobserved: nothing leaves history in the pane | medium | patch | a pane with 277 history lines before the swap, 0 after |
| `load` with the page current untested (the hook swaps on any select-window) | medium | patch | edge test: `save`, tags unset, page shown, `load` run by hand: btop's program at once, tagged |
| no focus indicator for btop | medium | defer | agents and CI draw `❯` from ESC [ I/O, which btop would read as keys; a pane border style is tmux's and hers |
| "no added tmux call" cannot tell a guard from none | low | patch | the check asserts the hook is an `if-shell -F` whose only `run-shell` is `-C`, and that nine switches respawn nothing; a process count of a `run -C` is not observable |
| a live pane tagged before the update keeps `@dash_told` and would be told ESC [ I/O as keys once btop runs | low | patch | the hook's swap unsets it |
| `prog()` comment ends mid-sentence | low | patch | rewritten |
| the test fails on a host without a real btop (kill-server needs one), the skip is silent | low | patch | a skip line; kill-server runs on the stand-in then |
| `show-hooks` printing nothing passes the no-run-shell check | low | patch | `[[ $h == "session-window-changed[51] if-shell -F "* ]]` |
| second session, ten quick presses, the dead `sp=` | low | patch | edge test: two dashboards give two btops, ten presses leak none; assignment removed |
| 45% arm of the sizing unverified | low | patch | an 80-row window: 34 rows |
| system pane narrower than btop's 80 columns | low | patch | README and CHANGELOG say ~106 columns; btop's own line is the message |
| README says story 4 and 5, then story 4; ten lines against "one line"; btop as prerequisite | low | patch/reject | README says story 4; the length stays (README is the behaviour reference); the missing-btop line covers the prerequisite |
| spec asks for `show`/`hide` in `tabrail-dash` | low | false | `wake` and the hook are them: the swap is a hook's `run -C`, the story says it is called from a guarded hook |
| `DASH=1` perf does not measure the hidden system pane | low | reject | `tabrail-perf-test` is at its 100 lines; the hidden pane is a bare `sleep` with no child |
| story acceptance (perf, slot, hist) not evidenced, tasks unticked | medium | patch | tasks ticked; slot, hist and the other tests ran; perf figures in the PR |

