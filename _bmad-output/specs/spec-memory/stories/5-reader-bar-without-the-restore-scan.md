---
title: 'Reader bar without the restore scan'
type: 'refactor'
created: '2026-12-07'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-memory/cost-today.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Every `tabrail-reader` call, a tab switch's `follow` included, first runs `pgrep -u $UID -f` over ~690 processes to see whether resurrect restores this server: ~42 ms of a reader move that now takes 104 ms at 50 tabs, over spec-performance's 100 ms (SPEC CAP-6).

**Approach:** Resurrect marks its restore in this server's tmux through its own hooks (`@resurrect-hook-pre-restore-all`, `-post-restore-all`), and `tabrail-reader` reads that mark without a process scan, for `follow` and `fit` inside the one query they make already. A mark left by a restore that died does not hold the reader forever.

## Boundaries & Constraints

**Always:**
- While a restore of this server runs, `tabrail-reader` does nothing, as today; another server's restore does not stop it (today: the restore's `TMUX` in `/proc/PID/environ`).
- A tab switch stays two tmux calls (`state`, `move`); no process spawned for the check.
- A stale mark (the restore process gone) counts as no restore: e.g. the mark holds the restore script's pid, checked with `[[ -d /proc/PID ]]`.
- Hooks the user may set in tmux.conf are not overwritten silently: if tabrail sets resurrect hook options, README says so.

**Never:** Change `tabrail-tmux ensure`'s own restore wait (not on the switch path); edit resurrect; test on the default socket.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Switch, no restore | `select-window` | reader in the new tab, no `pgrep` exec | N/A |
| Restore running | mark set, its pid alive | `follow` exits 0, nothing moves | N/A |
| Restore died | mark set, pid gone | `follow` moves the reader | N/A |
| Restore done | post hook ran | mark unset, `follow` moves | N/A |
| Real restore | resurrect save, kill, restore (as `test/tabrail-slot-test`) | every tab its slot, one reader | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-reader:17` -- the `pgrep` loop and its `environ` check; 83 lines.
- `tabrail-reader-move` -- `state`: `display` + two `list-panes` in one call; add the mark to its `display`.
- `tabrail-reader-size` -- `fit`'s query.
- `tabrail.tmux` -- sourced by vmConfig `tmux.conf:65`, before `resurrect.tmux` (88) and continuum (91): may set the resurrect hook options; 77 lines.
- `~/Dev/vmConfig/tmux.conf` -- no resurrect hooks set today; read only unless the hooks belong there.
- `test/tabrail-reader-test`, `test/tabrail-slot-test` -- the restore check runs with its own `@resurrect-dir`.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail.tmux` (or vmConfig, then lde/ branch, commit, push, merge there) -- pre and post restore hooks set and clear the mark.
- [ ] `tabrail-reader`, `tabrail-reader-move`, `tabrail-reader-size` -- read the mark in the existing queries; drop the `pgrep`.
- [ ] tests -- the matrix rows; count execs per switch as spec-performance story 3 did (a counting `tmux`/`pgrep` shim first in PATH).
- [ ] `README.md` -- the reader's restore wait; Files table if a file is added.

**Acceptance Criteria:**
- Given three runs of `tabrail-perf-test 5 75`, none of them warning about idle halves on stderr, then the median of the three 75-tab reader medians is at most 100 ms, against 133 ms in cost-today.md's baseline (one run proves nothing here: the three spanned 120-154 ms).
- Given a throwaway server with a resurrect save and restore, then every tab has its slot and one reader, as before.
- Given `test/tabrail-reader-test`, `test/tabrail-slot-test`, `test/tabrail-bar-test`, then all pass.

## Verification

**Commands:**
- `./test/tabrail-reader-test`, `./test/tabrail-slot-test`, `./test/tabrail-bar-test`, then three `./test/tabrail-perf-test 5 75`, one at a time -- expected: no FAIL; reader median as above.
