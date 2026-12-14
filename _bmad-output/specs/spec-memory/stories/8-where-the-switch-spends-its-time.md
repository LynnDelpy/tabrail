---
title: 'Where a 75-tab switch spends its time'
type: 'refactor'
created: '2026-12-14'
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

**Problem:** At 75 tabs a tab switch takes 30 to 41 ms against 8 to 10 at 5 (3.7×, SPEC CAP-5 allows 1.5×), a Claude hook call 11.0 ms against 9.5 (limit 10) and the reader 54 ms (story 5) against CAP-6's 50. Story 6 took the 75 control clients away and the switch stayed where it was, so the wake-ups were not the cause (cost-today.md, "After the hub").

**Approach:** Measure before changing. Time each step of one switch and one hook call at 5 and 75 tabs, name the steps that grow with the tab count, and fix those only. Two candidates, both unmeasured: the shown sidebar's `list-panes -s` on every frame (tmux reads /proc for every tab's pane) and `frame.rs` writing all the menu files before it returns the frame.

## Boundaries & Constraints

**Always:**
- The measurement comes first, in Implementation Notes: its method, a per-step breakdown at 5 and 75 tabs, three runs, none warning about idle halves, before any code changes.
- Each change is measured by itself: three runs after it, its effect in the notes. A change that moves nothing is reverted.
- Behaviour exactly as today: drawing, clicks, menus, drags and ghosts, timers, widths, `tabrail-tmux refresh`, shown/hidden rules (spec-performance story 2), story 6's connection.
- If the targets cannot be reached by code that keeps behaviour, the notes name the step that sets the floor and by how much. The build does not change the targets.

**Never:** A cache that can show a stale tab or menu; a crate; test on the default socket or run two tabrail tests at once.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Reference | `tabrail-perf-test 5 75`, 5-tab line | switch, hook, reader as today | N/A |
| 75 tabs | the same, 75-tab line | switch median at most 1.5× the 5-tab one (also `switch@hooks`), hook at most 10 ms, reader at most 50 ms | the floor named, see Boundaries |
| One switch | 75 tabs, one `select-window` | each step timed per process: shown sidebar, next sidebar, tmux, reader | N/A |

</frozen-after-approval>

## Code Map

- `src/frame.rs`, `src/turn.rs` -- what the shown sidebar asks tmux per frame (`display`, `list-panes -s`) and the menu files it writes before it returns.
- `src/shown.rs` -- which sidebar is shown; the hidden ones stay idle.
- `tabrail-reader`, `tabrail-reader-move` -- the reader's two calls per switch.
- `test/tabrail-perf-test`, `test/tabrail-perf-test-mem` -- the instrument; a per-step copy goes in the scratchpad, not in the repo, until a step is worth keeping.
- `~/Dev/vmConfig/tmux-claude-state` -- the hook, one tmux call; read only here, a change goes on its own `lde/` branch there.

## Tasks & Acceptance

**Execution:**
- [ ] measurement -- per-step breakdown of a switch and a hook call at 5 and 75 tabs, in Implementation Notes before any change.
- [ ] fixes -- one change per step that grows with the tab count, each with its three runs.
- [ ] `README.md` -- the Fast bullet's numbers.

**Acceptance Criteria:**
- Given three runs of `tabrail-perf-test 5 75`, none of them warning about idle halves on stderr, then the median switch median (also `switch@hooks`) at 75 tabs is at most 1.5× the 5-tab one, `hook` at most 10 ms and reader at most 50 ms, or the notes name the step that sets the floor with its measured cost.
- Given every `test/tabrail-*-test`, run one at a time, then all pass.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- every `./test/tabrail-*-test`, one at a time, then three `./test/tabrail-perf-test 5 75` -- expected: no FAIL; the 75-tab line as in the ACs.
