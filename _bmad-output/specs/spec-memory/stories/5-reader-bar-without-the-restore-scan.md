---
title: 'Reader bar without the restore scan'
type: 'refactor'
created: '2026-12-07'
status: 'done'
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

## Implementation Notes

- **Route:** `tabrail.tmux` sets the hook; `~/Dev/vmConfig/tmux.conf` has no `resurrect-hook` line and needed
  none (resurrect reads its hook options when a restore runs, so the order of sourcing does not even
  matter). Nothing was handed to the spec session.
- The mark is `@tabrail_restore`, the pid of `restore.sh`: the pre hook is `tmux set -g @tabrail_restore $$`
  (resurrect `eval`s it in `restore.sh`'s own shell; single quotes keep tmux off the `$$`, checked with
  `show -gv` on a throwaway server). The post hook is the one tabrail already owned
  (`tabrail-groups-keep load`) with `; tmux set -gu @tabrail_restore` last, so there is still one value.
  Each keeps its `if -F` guard: a hook the user set is left alone, and README says what to put in it.
- **`restoring` checks more than the story's example.** `[[ -d /proc/PID ]]` alone would hold the bar for
  as long as some other process happens to have a mark's recycled pid, so it also reads
  `/proc/PID/cmdline` (`mapfile`, a builtin: still nothing spawned) for `tmux-resurrect/scripts/restore.sh`,
  the substring the old `pgrep` and `tabrail-tmux ensure` use. A non-numeric mark counts as none.
  The story says "e.g." there, and the test has a row for it (the mark names a live `sleep`).
- The mark is read where the reader already asks tmux: `state()` (`follow`, `away`'s `state`), `fit`'s
  query, and for `slots`, `size`, `away` and `renew` the one `display` that replaced
  `tmux show -gv @tabrail_reader`. `MARK` is never empty (`-`): `@tabrail_reader` holds spaces and is last
  in each `read`, so an empty field would shift the command into the mark. In `state()` a live restore
  blanks `CMD`, which `follow` already treats as "nothing to do". A tab switch is still two tmux calls.
  The check moved behind the sourcing and, for `follow` and `fit`, behind the lock: a hook burst during a
  restore now takes the lock one at a time and exits after its one query.
- **Tests.** `test/tabrail-restore-test` (new) runs a stand-in `restore.sh` that evals the hooks in its own
  shell: running (the mark is its pid; a tab switch, `slots`, `fit` and the layout hook do nothing), done
  (the post hook cleared the mark, `fit` and `slots` work), killed without its post hook, the pid taken by a
  live non-restore, a mark that is no pid, and a restore that marked nothing on this server. The real
  restore is `tabrail-slot-test`, which notes the mark from a hook of its own mid-restore. The pgrep count is
  in `tabrail-move-test` (a logging `pgrep` first in PATH, with a control that a caller named
  `tabrail-reader` is logged: my first control failed because `bash -c 'one command'` execs it, so the
  shim's parent was no longer that process, and a shim that never matches would have passed vacuously).
  `tabrail-bar-test` faked a restore as a bare process with `TMUX` in its environment, which the old scan
  saw and the mark cannot; its stand-in now evals the hooks as resurrect does, and the row still says what
  it said.
- Mutations, each reverted and compared with `cmp` after: `-d /proc/PID` alone fails the recycled-pid row;
  a post hook without the clear fails "the mark is cleared"; `fit` without the check, `follow` without it
  and the `slots`/`size` group without it each fail the "does nothing" row; no pre hook fails the mark row,
  the "does nothing" row and two more. Against the real restore a missing pre hook fails the mark check
  **and** "the saved slots are slots again": the reader acting mid-restore damages the restore, so the
  mark is doing real work there, not only in the stand-in. The old `pgrep` put back fails `tabrail-move-test`.
- **A pitfall that cost a round.** `tabrail-tmux ensure` waited while *any* command line contained
  `tmux-resurrect/scripts/restore.sh`, my own harness commands included (a mutation script with that text
  in it). Every run started from one showed no sidebar, slot or reader at its first check and looked like
  a broken build. It was not; the patterns went into a script file. The story forbids touching ensure's
  wait, so it went to its own PR (#73, anchored to `bash …/restore.sh`) and no pitfall is added here.
  Also added, as the spec session asked: a test isolates `CLAUDE_CONFIG_DIR` like `XDG_STATE_HOME`.
- Sizes: `tabrail-reader` 97 to 99, `-size` 79 to 86, `-move` 37 to 39. `tabrail.tmux` was 117 lines on main
  (the story's Code Map said 77) and 123 with the hooks; at the spec session's request the three resurrect
  hooks moved into `tabrail-resurrect.tmux` (18 lines), sourced the way `tabrail-mouse.tmux` is, which
  leaves `tabrail.tmux` at 109. The hook values are unchanged (shown on a throwaway server), and the
  restore tests pass on the split.

## Measured

Three runs of `tabrail-perf-test 5 75` on this build, 540-545 s each, exit 0, nothing on stderr (no idle-halves
warning), one-minute load at start 2.62, 0.48 and 2.92:

```
tabs=5  reader=21/25/24ms   tabs=75 reader=54/66/48ms   (median of the three 75-tab medians: 54 ms)
```

Against the 133 ms of cost-today.md: the story's limit (at most 100 ms) is met. **CAP-6 itself (at most 50 ms
at 75 tabs) is not**: the median is 54 ms, one run reached 48. Where the rest goes was not looked into.
Same runs, not this story's: the 75-tab switch is 34/40/33 ms against 8/10/9 at 5 tabs and a hook call
15.3/17.3/14.7 ms, so CAP-5 is still open (story 6). `hist=0`, `pss` 78.6-78.7 MiB, `corner` 84.9 MiB.

## Left for Lynn

`tabrail-tmux restart` does not read `tabrail.tmux` again, so the running server has no pre-restore hook
until it does. That is worse than "the bar no longer idles": the real-restore mutant above (no pre hook)
shows the reader acting mid-restore and breaking the restored slots. So between pulling this build and
the commands below, a restore run by hand (prefix Ctrl-r) on the live server is worse than before this
story; the restore at tmux's own start (continuum) always sources the file first and is not affected.

```
tmux set -gu @resurrect-hook-post-restore-all   # optional: lets the new post hook (with the clear) in
tmux source-file ~/Dev/tabrail/tabrail.tmux     # hooks are indexed [50]: sourcing again replaces them
tmux show -g | grep resurrect-hook              # the pre hook prints  tmux set -g @tabrail_restore $$
```

Skipping the first line leaves the old post hook, which is harmless: the pid check ends a mark when its
restore does.
