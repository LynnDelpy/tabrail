---
title: 'Restart renews the slots'
type: 'chore'
created: '2026-12-07'
status: 'done'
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
- The respawned slot is the shape resurrect saves and restores (`badslots` in `test/tabrail-test-lib` finds none).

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
- `test/tabrail-slot-test` -- slot shapes, restore; 99 lines.
- `test/tabrail-test-lib` -- `pids`, `gone`, `badslots`, `allslots`.
- `README.md` -- "`tabrail-tmux restart` leaves the reader and the slots running".

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-tmux` -- `restart` respawns slots too, guarded per pane; stay under 100 lines (move a function out if needed).
- [x] new test or a split of `test/tabrail-slot-test` -- the matrix rows.
- [x] `README.md` -- restart renews the slots, leaves the reader.

**Acceptance Criteria:**
- Given a throwaway server with old bash slots, when `tabrail-tmux restart` runs (with `TMUX` set to the test socket), then `ps` shows no `bash` for any slot, every slot's `history_size` is 0, every tab has one slot or the reader, and the reader's pane id and pid are unchanged.
- Given `test/tabrail-slot-test` and `test/tabrail-reader-test`, then both pass.

## Verification

**Commands:**
- the new slot-restart test -- expected: all ok.
- `./test/tabrail-slot-test`, `./test/tabrail-reader-test`, one at a time -- expected: no FAIL.

**Manual checks (if no CLI):**
- After merge, live: `git -C ~/Dev/tabrail pull && cargo build --release --offline && ~/Dev/tabrail/tabrail-tmux restart`, then `pgrep -fc '^bash .*/tabrail-slot'` prints 0 (the user runs this, never the agent).

## Implementation Notes

- **`renew` went into `tabrail-reader`, not `tabrail-tmux`.** The story offered "move a function out if
  needed" to keep `tabrail-tmux` under 100 lines, but the reader already owns the slots (`slots`,
  `follow`, `fit`, `start`, `mkslot`), and `tabrail-tmux`'s one-line `reader()` wrapper already
  returns without doing anything when `@tabrail_reader` is unset -- which is the matrix's "No reader"
  row for free, with no code of its own. `restart` grew no line at all: `corner restart` became
  `reader renew; corner restart`. `tabrail-reader` is 97 lines and `tabrail-tmux` still 99, and no
  unrelated function had to move.
- The guard is in the same tmux command as the respawn, as the Boundaries require:
  `tmux if -F -t "$id" '#{@reader_slot}' "respawn-pane -k -t $id '$D/tabrail-slot'"`. A pane that
  became the reader since the listing has had `@reader_slot` unset by `start`, so the body never runs
  and a chat is never respawned out from under itself.
- **One existing assertion changed by design.** `test/tabrail-slot-test`'s "restart keeps every slot"
  compared `pane_id:pane_pid` before and after a restart. Respawning a slot necessarily gives it a new
  process, and the matrix says "respawned, same shape, same pane ids", so it now asserts the pane ids
  are unchanged and the pids are not. That is the story's intent, not a test relaxed to fit the code;
  `test/tabrail-reader-test`'s "restart keeps the reader's pid" had to keep passing untouched, and
  does, which is the other half of the same rule.
- Tests are a new `test/tabrail-slot-test-restart`, 36 lines, sourced before the save part so it
  reuses the server. The old shape comes from `git show 1a8f5b7:tabrail-slot` run in each slot pane,
  and that state is asserted before the restart (`comms` is `bash`, `badslots` is not empty), so the
  renewal has a positive control rather than only an after-state.
- Mutation: removing `reader renew` from `restart` fails 4 checks, including a cascade into the save
  check, since the old bash slots then survive into the resurrect save.

## Verification gap worth naming

The race row's check runs the exact `if -F` command `renew` runs, against a pane whose `@reader_slot`
was just removed, and the pane is left alone. But it does not go through `renew` itself, because a
pane without that option is never in `renew`'s listing in the first place. So the guard as `renew`
uses it is covered indirectly -- by the reader never being listed and never respawned, which
`test/tabrail-reader-test` and the "reader is left alone" check both pin -- plus that command-shape
check. Staging the true race, a mark vanishing between the listing and that pane's own command, is
not reachable from a test without a shim between the two, and the story's error-handling cell asks
only that "the `if -F` body skips it", which is what is tested.

## Left for Lynn

The payoff is live, and only she can take it: 52 of her slots still run the pre-story-5 bash. After
this merges, in `~/Dev/tabrail`:

```
git switch main && git pull --ff-only && cargo build --release --offline && ./tabrail-tmux restart
pgrep -fc '^bash .*/tabrail-slot'     # expect 0
```

The story says she runs this, never the agent, and nothing here touches her tmux.
