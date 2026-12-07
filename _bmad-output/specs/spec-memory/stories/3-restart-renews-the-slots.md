---
title: 'Restart renews the slots'
type: 'chore'
created: '2026-12-07'
status: 'ready-for-dev'
baseline_commit: 'c9bb1d7b21963990218e6c762a6a2b0cd41f1bfb'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** 52 of the live server's 72 slots still run `bash tabrail-slot` from before spec-performance story 5 (17 MiB PSS), because `tabrail-tmux restart` respawns only sidebars; slots also keep text a restore wrote (SPEC CAP-2).

**Approach:** `tabrail-tmux restart` also respawns every slot with the current `tabrail-slot`, which (story 2) starts with no history and waits as a plain sleep. The reader pane, its process and its conversation are left alone.

## Boundaries & Constraints

**Always:**
- A pane that became the reader between the listing and its respawn is never respawned: check `@reader_slot` in the same tmux command as the respawn.
- Every tab keeps exactly one slot or the reader; zoomed tabs stay zoomed.
- The respawned slot is the shape resurrect saves and restores (`badslots` in `tabrail-test-lib` finds none).

**Never:** Respawn or move the reader; edit vmConfig; test on the default socket.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Old slots | 3 tabs, slots running `git show 1a8f5b7:tabrail-slot` (bash waits) | after restart: no `bash` slot, `badslots` empty | N/A |
| New slots | slots already plain sleeps | respawned, same shape, same pane ids | N/A |
| Reader | reader in tab 1, chat running | same pane id and pid after restart | N/A |
| Race | reader moves into a slot during restart | that pane not respawned | the `if -F` body skips it |
| No reader | `@tabrail_reader` unset | no slots exist, nothing to do | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-tmux:70` -- `restart`: respawns `@sidebar` panes only; 96 lines.
- `tabrail-slot` -- what a respawned slot runs: checks, mark, `cd /`, then the sleep pair.
- `tabrail-slot-test` -- slot shapes, restore; 99 lines.
- `tabrail-test-lib` -- `pids`, `gone`, `badslots`, `allslots`.
- `README.md` -- "`tabrail-tmux restart` leaves the reader and the slots running".

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-tmux` -- `restart` respawns slots too, guarded per pane; stay under 100 lines (move a function out if needed).
- [ ] new test or a split of `tabrail-slot-test` -- the matrix rows.
- [ ] `README.md` -- restart renews the slots, leaves the reader.

**Acceptance Criteria:**
- Given a throwaway server with old bash slots, when `tabrail-tmux restart` runs (with `TMUX` set to the test socket), then `ps` shows no `bash` for any slot, every slot's `history_size` is 0, every tab has one slot or the reader, and the reader's pane id and pid are unchanged.
- Given `tabrail-slot-test` and `tabrail-reader-test`, then both pass.

## Verification

**Commands:**
- the new slot-restart test -- expected: all ok.
- `./tabrail-slot-test`, `./tabrail-reader-test`, one at a time -- expected: no FAIL.

**Manual checks (if no CLI):**
- After merge, live: `git -C ~/Dev/tabrail pull && cargo build --release --offline && ~/Dev/tabrail/tabrail-tmux restart`, then `pgrep -fc '^bash .*/tabrail-slot'` prints 0 (the user runs this, never the agent).
