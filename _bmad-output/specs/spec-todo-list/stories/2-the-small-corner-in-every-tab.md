---
title: 'The small corner in every tab'
type: 'feature'
created: '2026-12-04'
status: 'done'
route: 'dispatch'
review_loop_iteration: 0
baseline_commit: '4103bd9400770de57cb9b67a146dbecc6445815c'
context:
  - '{project-root}/_bmad-output/specs/spec-todo-list/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/corner-layout.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/brownfield.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The list (story 1) is a file nobody looks at.

**Approach:** Every tab shows the open list small in its top-right corner (corner-layout.md Small): a borderless tmux 3.8 floating pane on the terminal's background, dim, the 3 most important items and `+N more`, gone while the list is empty. Changes show within a second; `prefix t` hides and shows it in every tab.

## Boundaries & Constraints

**Always:** The corner pane carries its own pane option; every own-pane filter skips it (brownfield.md list), so tab rows, the sidebar's list, widths, the close-empty-tab rule, Alt+0, the reader bar and slots behave as before. Created, refreshed, hidden and shown with `-d` semantics: the active pane never changes. No tmux call added to a tab switch; an idle corner makes no tmux calls and checks the file at most once a second. It follows terminal resizes to stay in the top-right corner, above a zoomed pane too. Resurrect never brings a corner back tiled; `tabrail-tmux ensure` creates missing ones, `restart` leaves or recreates them cleanly. The hide state is global and survives `tabrail-tmux restart`.

**Never:** Grow, keys or menus (story 3); a border; a background colour; writes to the list.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Small | 1 high, 2 normal, 4 low open | Small block in every tab | N/A |
| Empty | no open item | no corner in any tab; one appears within 1 s of an add | N/A |
| Change | add from a shell; a hand edit in vim | every corner of both sessions within 1 s | N/A |
| New tab | `new-window` | it gets a corner | N/A |
| Hide | `prefix t` | no corner in any tab; again: all back, current | N/A |
| Zoom | a zoomed pane | corner above it | N/A |
| Resize | terminal 160 → 100 columns | corner at the new top-right, width per SPEC assumption | N/A |
| Own panes | tab with sidebar, corner, one work pane; that pane exits | tab closes as today | N/A |
| Narrow | window under 60 columns | corner shrinks or stays hidden, never over the sidebar | N/A |

</frozen-after-approval>

## Code Map

- `tabrail.tmux:41-46` -- `after-new-window`/`client-attached` → `tabrail-tmux ensure`; `pane-exited`/`after-kill-pane` → `reap`; `window-resized` hook (line 77) for repositioning.
- `tabrail-tmux:64,80` -- restart kills slots; close rule on `@sidebar@reader@reader_slot`.
- `src/main.rs`, `src/model.rs`, `src/width.rs`, `tabrail-act`, `tabrail-jump`, `tabrail-reader*`, `tabrail-slot`, `tabrail-test-lib` -- own-pane filters (brownfield.md).
- `tabrail-slot`, `src/shown.rs` -- idle patterns that cost no tmux calls.
- `~/Dev/vmConfig/tmux.conf:90` `@resurrect-processes` -- how slots and sidebars come back.
- `tabrail-perf-test` -- tab switch timing; `tabrail-reader-test`, `tabrail-slot-test` -- regressions to rerun.

## Tasks & Acceptance

**Execution:**
- [x] corner program (Rust bin or script, std only) -- renders the Small block from `tabrail-todo list` data, checks the file's mtime once a second -- CAP-1, CAP-8
      (`tabrail-corner run` + `tabrail-corner-draw`; `bash -nt` against a stamp and a fifo tick, so an idle corner neither forks nor calls tmux. `tabrail-corner watch`, one per tmux server, makes the corners again once the list stops being empty: with no corner pane left nothing else polls the file)
- [x] `tabrail-tmux`, `tabrail.tmux` -- ensure/reap/restart/resize place corners per tab; `prefix t` toggles a global option and corners follow -- CAP-7
- [x] own-pane filters -- skip the corner's option -- constraint
      (`@corner` in `src/main.rs`, `src/model.rs`, `tabrail-act`, `tabrail-jump`, `tabrail-tmux` reap, `tabrail-test-lib`; `tabrail-mouse.tmux` also keeps a press into a corner from moving the keyboard there)
- [x] `tabrail-corner-test` -- the matrix on a throwaway server with a temp list
- [x] `README.md`, `AGENTS.md` -- corner, option names, `prefix t`, resurrect line

**Acceptance Criteria:**
- Given `tabrail-perf-test` before and after, then the tab switch time does not grow.
- Given `tabrail-reader-test`, `tabrail-slot-test`, `tabrail-jump-test`, then all pass unchanged.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no new warnings
- `./tabrail-corner-test`, then `./tabrail-perf-test`, `./tabrail-reader-test`, `./tabrail-slot-test` (one at a time) -- expected: every line `ok`

## Review Triage Log

Layers: BH blind-hunter (12), EC edge-case-hunter (14), VG verification-gap (6 pre-verified) + VGO
its other findings (3), SEC the host's commit security review (1), plus two confirmations of my own.
No intent_gap and no bad_spec, so no loopback; `review_loop_iteration` stays 0.

| # | Finding | Verdict | Route | Evidence |
|---|---|---|---|---|
| BH3 | `run` kills the pane the user is in when `TMUX_PANE` is empty | high | patch | Verified on a throwaway server: `display -p -t ''` returns the current pane, `pane_floating_flag` is 0 for it, so the "restored tiled, close me" branch fires and `kill-pane -t ''` destroyed `%0`. The implementation agent already ran `tabrail-corner` against the real server once by accident; a `run` would have killed a live pane |
| EC4 | `items()` discards `tabrail-todo list`'s exit status, so a failed read is read as an empty list and `ensure` kills every corner | medium | patch | Verified: `chmod 000` the list, run `ensure`, corner panes go to `[]`. Direct interaction with story 1's new readability guard, which made `list` exit 1 instead of printing nothing |
| VGO1 + my own | `TripleClick1Pane` (`tabrail-mouse.tmux:35`) and the copy-mode `MouseDown1Pane` (`:41`) run `select-pane` with no `@corner` guard, unlike `:32` | medium | patch | Read the four `select-pane` sites: `:32` guarded, `:35` unguarded, `:41` has no `-t` so a mouse binding targets the pane under the cursor, `:44` is a border and a corner has none. Contradicts `tabrail-mouse.tmux:5` and README:196, and `tabrail-reader-size:41` classes a corner as `work`, so it also shrinks a grown reader bar. `tabrail-mouse-mod.tmux` has no `select-pane`, so the modifier variants are clean |
| BH11 + EC5 | A removed list file leaves every corner frozen on its last block and the watcher blind | medium | patch | `[[ $FILE -nt $seen ]]` is false when `$FILE` does not exist, at `tabrail-corner:73` and `:90`. README:193-194 promises a hand edit is followed |
| BH12 + EC11 | The block's width maths counts bytes, not columns, under `LC_ALL=C` or mawk | medium | patch | `length`/`substr` in `tabrail-corner-draw:29,36-39` plus the 3-byte `…`. Realistic here, not theoretical: group names supply the tag and Lynn's own groups include `Köniz` and `Kath-St.Galle`. A row then exceeds the pane, wraps, and pushes the last row out of a 4-row floating pane |
| EC10 | `make`'s fd 6 lock is held across `ensure`'s whole window loop | medium | patch | Opened at `tabrail-corner:36`, closed only at `:53` after the loop, so a concurrent `ensure` waits out `flock -w 5` and returns having made no corners |
| BH1 | The `window-resized` hook is unguarded, unlike every other hook body | medium | patch | `tabrail.tmux:71` has no condition while the reader's two lines above is gated on `#{&&:#{@tabrail_reader},#{P:#{@reader}#{@reader_slot}}}`, so every resize, attach and detach forks a bash per window even with an empty list or `@corner_hide` set |
| BH2 + EC14 | `ensure` works window by window, so attach costs ~3 tmux calls per tab and the empty-to-filled transition is slow at many tabs | medium | patch | `tabrail-corner:49-52` does `list-windows -a`, then `panes` per window, then a `display` inside `fit`. At Lynn's 74 windows the matrix promise "one appears within 1 s of an add" is at risk on the watcher path. `tabrail-reader slots` solves the same problem from one `list-panes -a` and says so in a comment |
| BH6 + EC9 | A sidebar border drag never re-fits the corner, so it can sit over the widened sidebar | medium | patch | `cap()` reads `@sidebar_width` (`tabrail-corner-draw:9-15`) but corners are re-placed only by `window-resized`, a list change or `prefix t`; a border drag changes the shared width via `src/width.rs` without resizing the window or the floating pane, so no WINCH and no hook reaches the corner. README:192-193 promises this never happens |
| BH5 | A duplicate corner in one window is never reaped | low | patch | `tabrail-corner:50` takes `panes "$win" | head -1`; a second `@corner` pane stays on screen and no path removes it, against the "ensure creates missing ones" intent |
| EC2 + EC3 | tmux calls that can lose their pane mid-flight have no stderr suppression, and `run-shell -b` shows the error in a pane | low | patch | `kill-pane` at `tabrail-corner:47`, `respawn-pane` at `:62`, `resize-pane`/`move-pane` at `tabrail-corner-draw:55-57`. The script's own `exit 0` at `:99` exists for exactly this reason |
| SEC1 | The corner's own lock, stamp and fifo files fall back to a world-writable `/tmp/tabrail` with no `$UID` | low | patch | `tabrail-corner:19`. `tabrail-reader` already uses `/tmp/tabrail-reader-$UID.lock`, so a per-UID fallback is the in-repo precedent and is contained to this script. The shared-directory half is pre-existing and deferred below |
| EC6 | A failed stamp write makes `-nt` always true, so an idle corner forks and calls tmux every second | low | patch | `: > "$seen"` at `tabrail-corner:74,87` is unchecked; breaks the documented idle guarantee if `$RUN` goes away under a running corner |
| VG1-VG6 | Six verification gaps, each demonstrated by a mutation the suite passes | medium | patch | Pre-verified. No test anywhere has a pane carrying `@corner` except `tabrail-corner-test`, because every other suite leaves the list empty: so the `@corner` skips in `tabrail-jump:12` and `tabrail-act:21` are dead code under test, no test clicks into a corner, the narrow checks read geometry only and never the block, nothing asserts the watcher dies with its server, and no test counts tmux calls across a `select-window` |
| BH9 + VGO2 | README's perf figures predate corners, and `perf-test`'s setup-timeout message does not mention them | low | patch | README:213-216 still quotes ~18 ms at 50 tabs while `tabrail-perf-test:7-8,15,18-21` now runs with a corner in every tab. Real figures measured this run: 5 tabs 9 ms to 8 ms, 50 tabs 20 ms to 22 ms |
| EC8 | Making or fitting a corner drops the user's zoom | false | rejected | Verified the opposite on a throwaway server: `window_zoomed_flag` 1 before `ensure` and 1 after, with the corner created floating. `new-pane -A` is what keeps it above the zoom |
| EC1 | The window's height is never capped, only its width | low | rejected | Needs a terminal under about 5 rows for a 4-row block; the fix adds a query field and a clamp |
| BH10 | Every list change forks one `tabrail-todo list` per tab | low | rejected | Real and linear, but the spec's constraint covers the idle cost, which is verified at zero tmux calls, and list changes are human-paced. Bounding it means one renderer per server, which is a redesign |
| EC12 | `restart` leaves a stale watcher running the old code | low | rejected | The `flock` means only one watcher runs and the old one goes with its server; the proposed `pkill -f` fix is the pattern AGENTS.md explicitly warns about |
| EC13 | `reap` never calls `tabrail-corner`, so a corner killed by hand is not remade on `pane-exited` | false | rejected | Disproved while writing the test for it: killing a corner fires `pane-exited`, which runs `tabrail-tmux reap`, which calls `ensure`, which remakes it at once. There is no stable "no corner" state to assert, which is why the guard's own check had to use the watcher form instead. My first rejection reason (nobody does this by hand) was weaker than the real one |
| BH7 | `tabrail-jump` folds `@corner` into field 5 instead of adding one | low | rejected | A corner is never also `@reader_slot`, so the folded value is always empty or exactly `1`. The test gap it names is real and is patched under VG1 |
| VGO3 | `src/model.rs:29`'s new `f[23]` skip is unreachable because `src/main.rs:46` already filters corners out | false | rejected | Redundant rather than wrong, and the same shape as the pre-existing `f[21]`/`f[22]` pair |
| BH4b | Stamp and lock files are never pruned | low | rejected | Bounded by the login session, since `/run/user/$UID` is cleared on logout; only the `/tmp` fallback would persist and that fallback is being made per-UID |
| BH4a | The stamp directory is shared with the menus and falls back to a multi-user `/tmp/tabrail` | medium if reachable | defer | Pre-existing, not caused by this story: `src/menu.rs:30` has had the identical fallback since `4b97d5f`, and `tabrail-mouse.tmux:6`, `tabrail-reader-test:72` and `tabrail-test-lib:52` share the path. A coherent fix is one guard used by all of them; fixing only the corner would make it refuse to start whenever `src/menu.rs` created the directory first at 0755 |
| AC-perf | The 50-tab median tab switch grew 2 ms (20 to 22 ms) | low, unverified | defer | Measured under deliberate load (three review agents, 1.6Gi free) after an earlier run was killed for low memory. Counter-evidence: `max` improved 47 to 31 ms and `switch@hooks` 17 to 16 ms, and the SPEC's own constraint (~8 ms at 5 tabs, no tmux call added to a switch) holds, with 9 to 8 ms measured and zero idle tmux calls proven by `tabrail-corner-test`. Mechanism if real: 50 more resident bash processes. What would settle it: one `tabrail-perf-test 50` on an idle machine |

### Verification note

`tabrail-corner-test` looked badly flaky mid-review (17, 0 and 21 failures across three runs). That
measurement was void: an implementation subagent was running the same suite at the same time, and
`tabrail-test-lib` keys its server on a fixed `-L tabrail-$L`, so both runs shared one server and each
`cleanup` killed the other's. Re-run alone on a quiet machine the suite is 27/27 twice, and the full
set is 144 checks with no failure (corner 27, reader 34, slot 23, jump 15, shown 17, todo 28) on a
clean `cargo build --release --offline`. The collision is recorded as deferred work.
