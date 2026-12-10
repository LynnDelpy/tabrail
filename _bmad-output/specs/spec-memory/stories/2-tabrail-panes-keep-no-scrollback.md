---
title: "tabrail's panes keep no scrollback"
type: 'bugfix'
created: '2026-12-07'
status: 'in-progress'
baseline_commit: 'c9bb1d7b21963990218e6c762a6a2b0cd41f1bfb'
route: 'dispatch'
review_loop_iteration: 0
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
- `tabrail-chat` keeps its cursor on the input row and cannot be homed, so it drops the pane's
  history instead whenever the pane has fewer rows than before (`src/chat/main.rs`,
  `term::drop_history`, one `clear-history` per shrink and none otherwise).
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
- Left alone on purpose: the todo corners. `tabrail-corner-draw` clears with `ESC[2J` too, so a
  corner's pane does keep scrollback, but CAP-1 names the sidebars, the slots and `tabrail-chat`
  only, and a corner redraws just when the list changes. Noted on the todo list instead.
