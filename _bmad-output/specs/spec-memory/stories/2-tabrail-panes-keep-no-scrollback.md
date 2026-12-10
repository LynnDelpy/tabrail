---
title: "tabrail's panes keep no scrollback"
type: 'bugfix'
created: '2026-12-07'
status: 'done'
baseline_commit: 'c9bb1d7b21963990218e6c762a6a2b0cd41f1bfb'
route: 'dispatch'
review_loop_iteration: 1
context:
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-memory/cost-today.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A sidebar shown again, or resized, repaints after `ESC[2J`, and tmux's `scroll-on-clear` moves the old screen into the pane's history: 417752 lines, ~380 MiB of the live server, up to 42 MiB per sidebar, also captured by every resurrect save and written back on restore (SPEC CAP-1, cost-today.md). `tabrail-chat` clears the same way; restored slots start with saved text.

**Approach:** A sidebar, a slot and `tabrail-chat` in the reader pane drop their pane's history when they start (what a restore or an older tabrail left) and never add to it while they run. After the upgrade's `tabrail-tmux restart` the respawned sidebars start empty.

## Boundaries & Constraints

**Always:**
- Screens look the same: a full repaint still replaces every row, after a resize too.
- Copy mode in the reader bar (a drag copies its text) works as today.
- Only the pane's own history: never another pane's, never a global option.

**Never:** Change `history-limit` or resurrect settings; touch the tabs' own panes; test on the default socket.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Shown again | 40 switches over 75 tabs | every sidebar `history_size` 0 | N/A |
| Resize | outer terminal 160x46 to 120x30 and back | sidebar and slot history 0 | N/A |
| Bar grown | `tabrail-reader size` up and down | reader and sidebar history 0 | N/A |
| Restored | pane holds 5000 lines of saved text when tabrail starts | history 0 once drawn | N/A |
| Old tabrail | sidebar with history, `tabrail-tmux restart` | history 0 | N/A |

</frozen-after-approval>

## Code Map

- `src/draw.rs:47` -- `changes`: `ESC[2J` when the remembered lines are empty.
- `src/turn.rs:92` -- empties them when the size changed; `turn` line 35 resets `drawn` when hidden.
- `src/main.rs:44` -- start: `set -p @sidebar 1` over the control connection; the place for a start-up command.
- `src/chat/main.rs:70` -- `tabrail-chat`'s own `changes`, same clear.
- `src/chat/tmux.rs` -- finds the chat's pane when it is the reader.
- `tabrail-slot` -- 30 lines; marks the slot in one tmux command, then waits.
- `tabrail-shown-test`, `tabrail-slot-test`, `tabrail-chat-test` -- where history checks fit; `tabrail-test-lib` helpers.

## Tasks & Acceptance

**Execution:**
- [x] `src/main.rs` / `src/draw.rs` / `src/turn.rs` -- sidebar: no history at start, none added by a repaint.
- [x] `src/chat/` -- the same for `tabrail-chat` when it is the reader (or in any pane: it keeps its own scrollback).
- [x] `tabrail-slot` -- drop the pane's history in the command that marks it.
- [x] tests -- the matrix rows on a throwaway server, one tabrail test at a time.
- [x] `README.md` -- Fast bullet: tabrail's panes keep no tmux scrollback.

**Acceptance Criteria:**
- Given `tabrail-perf-test 5 75` after this story, then `hist=0` at both counts and `grow` lower than story 1's baseline.
- Given a throwaway server with a resurrect save and restore (as `tabrail-slot-test` does), then every sidebar and slot has `history_size` 0 and their saved pane contents are one screen at most.
- Given every `tabrail-*-test`, then all pass.

## Design Notes

Probe (cost-today.md): `set -p scroll-on-clear off` on the pane keeps history at 0 through 800 clears; `clear-history -t PANE` drops what is there. Dropping `ESC[2J` alone also works for the sidebar (it writes every row, each with `ESC[K`) but not for text a restore wrote before tabrail started, which still needs one `clear-history`. Freed lines are reused by tmux; the live server's RSS falls only at its next restart.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- `./tabrail-perf-test 5 75` -- expected: `hist=0` at both counts.
- each `./tabrail-*-test`, one at a time -- expected: no FAIL.

## Implementation Notes

- The probe's mechanism (cost-today.md): `scroll-on-clear off` on the pane and one `clear-history`
  when the program starts. Four places set it, because four programs own one of these panes:
  `src/main.rs` (the sidebar, over its control connection, one command per line), `src/chat/term.rs`
  (`tabrail-chat`, which finds its pane by its terminal, since the reader command unsets
  `TMUX_PANE`), `tabrail-slot` in the command that marks the slot, and `tabrail-reader start`, which
  respawns a slot that may not have marked its own pane yet -- without that last one the bar's pane
  kept `scroll-on-clear` on whenever `start` won the race with `tabrail-slot`, which the first run of
  `tabrail-hist-test` caught.
- `scroll-on-clear` is not the whole story, and this was the story's one real find: a pane that
  **loses rows** moves the rows below the cursor into its history whatever that option says (tmux's
  `screen_resize_y`), and a sidebar's cursor sat on the last row it had drawn. So every shrink cost
  it rows -- the reader slot split off a fresh tab (5 lines per sidebar), a terminal resize, the bar
  grown -- and `hist` would have stayed well above 0. `draw::changes` now leaves the cursor at home
  after every write and `src/main.rs` homes it before anything else is drawn, so tmux deletes the
  rows below it instead. Those initial escapes also had to be flushed: Rust's stdout is
  line-buffered, a string without a newline sat in the buffer until the first draw, and a hidden
  sidebar never draws -- that one cost a round of `tabrail-slot-test`'s restore check, where a
  restored sidebar's pane shrank by the reader's 4 rows before its first frame.
- `tabrail-chat` keeps its cursor on the input row and cannot be homed, so it first dropped the
  pane's history on every shrink instead. That was removed again in review (triage finding 1): the
  chat is on tmux's alternate screen, which keeps no history at all, so the shrink could never leak
  anything, while the `clear-history` it ran cancels copy mode and so could eat a drag's copy in the
  bar. What the chat needs is the one `clear-history` in `term::no_scrollback`, before `enter` turns
  the alternate screen on, which is where a restore's saved text is dropped.
- `src/draw.rs` and `src/turn.rs` needed nothing else: `ESC[2J` stays, so a full repaint still
  replaces every row, after a resize too.
- Tests: `tabrail-hist-test` is new and carries the matrix on one throwaway server (`scroll-on-clear`
  off on tabrail's panes and on no other, nine tabs shown again, 160x46 to 120x30 and back, the bar
  grown and made small, one screen at most for a save to take, 3000 lines in every sidebar dropped by
  `tabrail-tmux restart` with a tab's own pane keeping its own). `tabrail-test-lib` gained `hsize`
  (the history lines of tabrail's panes) and `over` (the panes holding more than one screen);
  `tabrail-slot-test` uses both around its resurrect save and restore, `tabrail-bar-test` after the
  bar is grown to 30 rows and made small, `tabrail-chat-test` after its answers and its resize and
  with 3000 lines in the pane when it starts.
- `./tabrail-perf-test 5 75`, release build of this story's code, load average 0.5, exit 0, nothing
  on stderr, no server left:

```
tabs=5  switch=9ms  max=25ms switch@hooks=8ms  hooks=9.8/s reader=75ms  idle=0.08% hook=9.5ms  hist=0 grow=0.2MiB pss=6.1MiB  ctl=5  corner=7.0MiB
tabs=75 switch=30ms max=43ms switch@hooks=24ms hooks=9.8/s reader=120ms idle=0.68% hook=11.6ms hist=0 grow=1.2MiB pss=79.6MiB ctl=75 corner=85.4MiB
```

- `hist=0` at both counts, against story 1's 1483 and 1699. `grow` 0.2 and 1.2 MiB against the split
  baseline's 0.4 and 2.3, so the switches now cost the server about half the RSS they did. `pss`
  6.1/79.6 and `corner` 7.0/85.4 are the baseline's figures to the decimal: this story spawns
  nothing and holds nothing. One run settles those four fields (they repeat to within 0.2%); the
  speed fields are not a claim on one run, but 9/30 ms switch and 75/120 ms reader fall inside the
  spread of story 1's three clean runs, so nothing here shows up as slower.
- Every `tabrail-*-test` passes, one at a time. Two runs of one test back to back on the same socket
  fail on "server exited unexpectedly" (the known leftover-socket collision), so they were spaced.
- Verified independently of the implementation run, since story 1's lesson was that a green report
  can come from a file that no longer exists: `./tabrail-perf-test 5 75` here gave `hist=0` at both
  counts, `grow` 0.1 and 1.2 MiB, `pss` 6.1/79.5 and `corner` 6.2/84.6, exit 0, nothing on stderr
  (load 4.14 at start, 2.15 after). All 23 suites, one at a time: 489 checks, 0 FAIL. Three mutations
  rebuilt one at a time: dropping the `ESC[H` fails 7 checks of `tabrail-hist-test`, dropping the
  sidebar's `scroll-on-clear off` fails 8, gutting `tabrail-slot` fails `tabrail-slot-test` on both
  the save size and the post-restore history. One mutation of mine silently did not apply (a `sed`
  that never matched) and the green result looked like coverage for a moment: assert a mutation is
  present before trusting that it was caught.
- Two tmux facts measured during the review, both of which change how this story should be read:
  a pane on the alternate screen keeps no history at all (so `tabrail-chat` needs only the one
  `clear-history` before `enter`, and a shrink there can leak nothing), and **a pane that grows takes
  rows back out of its history** (so the matrix's "Resize ... and back" row reads 0 on a broken build
  too; measure while the pane is small). Both are now in AGENTS.md's pitfalls.
- Left alone on purpose: the todo corners. `tabrail-corner-draw` clears with `ESC[2J` too, so a
  corner's pane does keep scrollback, but CAP-1 names the sidebars, the slots and `tabrail-chat`
  only, and a corner redraws just when the list changes. Noted on the todo list instead.

## Review Triage Log

Two layers ran on the merged commit (blind-hunter, verification-gap), read-only: no reviewer may run
a tabrail suite while this session owns the sockets. 25 claims. Three facts were measured on a
throwaway server before any of them was accepted or rejected, and two of those overturned a
reviewer's reasoning.

**Measured, and load-bearing for the verdicts below**

| Probe | Result |
|---|---|
| 3000 lines written to a pane on the alternate screen, then a 24 -> 10 row shrink | `history_size` 0 both times: tmux keeps no history for such a pane at all |
| `copy-mode -t P`, then `clear-history -t P` | `pane_in_mode` 1 -> 0: `clear-history` cancels copy mode |
| a pane grown back after a shrink that leaked history | 5 -> 53 -> **5**: a grow takes rows back *out* of the history |

**Patched in this follow-up (PR #65), most serious first**

| # | Claim | Verdict | What was done |
|---|---|---|---|
| 1 | `term::drop_history()` cannot do its job and cancels copy mode | confirmed by the first two probes | Removed the branch, `drop_history` and the `OnceLock`. `tabrail-chat` is on the alternate screen from `enter()` to exit, so no clear and no shrink can leak there and there was never history to drop; the call still ran and `clear-history` cancels copy mode, which a drag in the bar holds until its release copies. Pure cost against a frozen Boundary ("copy mode in the reader bar works as today"). `tabrail-chat-test`, `tabrail-bar-test` and `tabrail-chat-session-test` stay green with it gone, 66 checks: the branch was dead. The measurement is now in the `no_scrollback` doc comment so it is not re-added. |
| 2 | `draw::changes` has no unit test | confirmed | `src/draw/tests.rs`, 4 tests. The `ESC[H` mutation now fails `cargo test` in 0.01 s (3 of 4) where it previously needed a 21 s tmux run. `src/draw.rs` goes to 102 lines, just over the convention: the alternative is leaving the one function whose contract is now subtle covered only by a serialized tmux suite. |
| 3 | `hsize` sums an empty set to 0, so "no history" can pass with no panes | confirmed (`awk 'END { print s + 0 }'` on empty input prints 0) | The marked set is counted first: 3 sidebars, the reader and 2 slots. |
| 4 | Both resize rows prove no resize happened, and no slot ever shrank | confirmed | `shrink()` selects every tab, since tmux resizes a tab when it is shown (the idiom `tabrail-slot-test:69` already uses), and the window size is asserted at both ends. |
| 5 | `over()` has no positive control and is never called when it should be non-empty | confirmed | Asserted non-empty right after the plant, which makes every later `-z $(over)` mean something. |
| 6 | "3000 lines into **every** sidebar" was a sum `-gt 0`, which one sidebar satisfies | confirmed | All three sidebars must now hold history. |

**Rejected or corrected**

| # | Claim | Verdict |
|---|---|---|
| 7 | Of the eight history checks, `:29` ("and back to 160x46") is the one that cannot fail on the `ESC[H` mutation | **wrong in detail, and its reasoning is wrong.** `:29` did fail in the original mutation run; `:43` was the one spared. The row is weak, but because a grow takes rows back out of history (probe 3), not because a grow cannot add them. The original run's 7 failures were largely one nondeterministic early leak propagating forward; the hardened test's 2 are the deterministic detections. |
| 8 | `term::size()`'s `(80, 4)` fallback can fire a spurious `clear-history` | moot: the branch it depended on is gone. |

**Deferred, with the reasoning (see deferred-work.md)**

| # | Claim | Verdict |
|---|---|---|
| 9 | AC2 runs resurrect with pane-contents capture **off**, so "saved contents are one screen at most" measures a model of a save against a save that captured nothing | confirmed by reading both ends (`tabrail-slot-test:11` greps only `@resurrect-processes`; `@resurrect-capture-pane-contents 'on'` is vmConfig `tmux.conf:80`; `save.sh:252` gates `dump_pane_contents` on it). Deferred, not patched: it changes what an AC of a merged story measures, and the honest fix asserts the real artifact. Lynn's call. |
| 10 | `tabrail-chat` in a pane that is not the reader wipes that pane's scrollback and leaves `scroll-on-clear off` on it after exit | confirmed as behaviour. The frozen task line explicitly contemplates "in any pane", so whether this is wanted is frozen intent and not mine to settle. With finding 1 patched, the lingering option is the only residue. |
| 11 | `enter()` now blocks on two synchronous tmux calls before `stty raw` and before the alternate screen | plausible, not reproduced. The pitfall behind it is real and documented (a `run-shell` without `-b` holds tmux's queue for a whole resurrect restore), and `src/chat/tmux.rs` does the same lookup on a background thread with retries precisely for that reason. |
| 12 | The sidebar has one `clear-history` and no recovery, and draws with autowrap on | plausible, narrow. The autowrap choice is pre-existing and `draw::fit` relies on it. |
| 13 | `tabrail-reader start` sets `scroll-on-clear off` after `respawn-pane`, not before | confirmed, net effect nil: the `clear-history` in the same command list undoes anything the window leaks. Ordering is accidental rather than defended. |
| 14 | Mouse reporting is enabled before the control attach, so reports buffer across three blocking asks | plausible; a pre-existing ordering made newly visible by this story's flush. |
| 15 | AC1's `grow` is not among the fields the SPEC calls stable | confirmed. Two independent runs agree it roughly halved (0.4/2.3 -> 0.1/1.2 and 0.2/1.2), so the claim holds on two runs, not one, but `grow` is not in the SPEC's 0.2% set. |
| 16 | The matrix's "Restored" row is untested for slots, and "Old tabrail" plants text rather than letting a pre-fix sidebar write it | confirmed; CAP-2's story owns the pre-story-slot case. |
