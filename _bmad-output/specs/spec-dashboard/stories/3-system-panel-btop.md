---
title: 'The system panel runs btop only while the page is shown'
type: 'feature'
created: '2026-12-16'
status: 'ready-for-dev'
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
- [ ] `tabrail-dash` -- `show` and `hide` for the system pane, called from a guarded hook; respawn on quit.
- [ ] `tabrail.tmux` or `tabrail-dash.tmux` -- the hook, guarded by a format.
- [ ] `test/tabrail-dash-system-test` (new) -- the matrix rows, stand-in btop, keys only.
- [ ] `README.md`, `CHANGELOG.md` -- the system panel text, one line.

**Acceptance Criteria:**
- Given the page shown, then btop runs in the system pane; given another tab shown, then no btop process of that server exists; shown again, it runs again.
- Given `q` in btop while the page is shown, then btop runs again within 2 s.
- Given the keyboard in a stand-in that reads every key, then the focus key still moves it to the next panel.
- Given three runs of `tabrail-perf-test 5 75` (a single run swings up to 37%), then the median of the switch medians is at most 50 ms, and a switch between two other tabs makes the hook evaluate its format only, no `run-shell`.

## Verification

**Commands:**
- `./test/tabrail-dash-system-test`, `tabrail-slot-test`, `tabrail-hist-test`, one at a time, then `./test/tabrail-perf-test 5 75` -- expected: no FAIL.
