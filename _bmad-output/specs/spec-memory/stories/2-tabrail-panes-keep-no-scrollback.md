---
title: "tabrail's panes keep no scrollback"
type: 'bugfix'
created: '2026-12-07'
status: 'ready-for-dev'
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
- [ ] `src/main.rs` / `src/draw.rs` / `src/turn.rs` -- sidebar: no history at start, none added by a repaint.
- [ ] `src/chat/` -- the same for `tabrail-chat` when it is the reader (or in any pane: it keeps its own scrollback).
- [ ] `tabrail-slot` -- drop the pane's history in the command that marks it.
- [ ] tests -- the matrix rows on a throwaway server, one tabrail test at a time.
- [ ] `README.md` -- Fast bullet: tabrail's panes keep no tmux scrollback.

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
