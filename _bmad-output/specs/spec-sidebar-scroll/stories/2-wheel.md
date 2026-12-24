---
title: 'The wheel scrolls the sidebar'
type: 'feature'
created: '2026-12-24'
status: 'ready-for-dev'
baseline_commit: 'f253159'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-sidebar-scroll/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the sidebar asks tmux for mouse reports but `input::click` drops button 64 and 65: the wheel does nothing over it (SPEC CAP-2). Story 1 gives the sidebar a view; nothing yet moves it by hand.

**Approach:** the wheel is its own event (`control::Event::Wheel(up)`, never a `Click`: `drag.rs` would act on it), read where `read_clicks` reads the sidebar's reports (a report with a modifier bit is dropped, as `input/tests.rs` pins for the panels). A turn sums the notches that came in, asks for no new frame, and writes `@sidebar_scroll` (`set -g`, then the `sidebar-refresh` buffer as story 1's follow does) at 3 lines a notch, clamped to the list (`view`'s clamp). Probe first with a real SGR report through the outer server (`tabrail-reader-test`'s way) whether tmux hands the wheel to the sidebar pane; only if it does not, a binding in `tabrail-mouse.tmux`, guarded by `#{@sidebar}`.

## Boundaries & Constraints

**Always:**
- 3 lines a notch, one constant; a list that fits ignores the wheel (no write); a notch past either end writes nothing.
- No wheel while a drag is on (`self.drag` is some); a held modifier is nothing; a wheel over a work pane, the reader or a dashboard panel is that pane's, as before.
- Several notches in one turn are one write. A hidden sidebar gets none (it draws nothing and has no pointer over it).
- Files under 100 lines; unit tests beside the module; README, AGENTS.md (the mouse paragraph) and CHANGELOG with a `Check:` bullet. Synthetic names only; throwaway servers, one test at a time.

**Never:** a keyboard binding, a wheel handler that acts on a row, a tick or poll, a new tmux call per redraw.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Down | button 65, list longer than the room | `@sidebar_scroll` +3, redraw | N/A |
| Up | button 64 at 10 | 7 | N/A |
| Ends | down at the end, up at 0 | nothing written | N/A |
| Fits | list shorter than the room | nothing written | N/A |
| Burst | five notches in one read | one write, +15 clamped | N/A |
| Modifier | shift, meta or ctrl held | nothing | N/A |
| Drag | a left press held, then a notch | nothing | N/A |
| Other tab | wheel in tab A, switch to B (row in view) | B draws the same place | N/A |
| Work pane | wheel over a work pane | that pane's own | N/A |

</frozen-after-approval>

## Code Map

- `src/input.rs` (`click`, `read_clicks`: where 64 and 65 are dropped), `src/input/keys.rs` (`Up`/`Down` for the panels' wheel: the way it reads 64 and 65), `src/control.rs` (`Event`, `Tmux::keep`), `src/turn.rs` (`turn`, `clicks`: the new event's place and the drag check), `src/drag.rs` (`fold`: the write-and-refresh pattern), story 1's `src/draw/view.rs` (the clamp and the list length), `tabrail-mouse.tmux` (only if the probe says so).
- Tests: `src/input/tests.rs` (`the_wheel_is_a_step_and_with_a_modifier_nothing` is the panels'), new unit tests beside the event, `test/tabrail-reader-test` or a sibling for the real SGR wheel through the outer server, `test/tabrail-perf-test`.

## Tasks & Acceptance

**Execution:**
- [ ] The probe (a real wheel report reaches the sidebar: written into the story's notes), the event and its read, the turn's sum and write, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (wheel over the sidebar with more tabs than rows; `▼ N more` falls as the list moves).

**Acceptance Criteria:**
- Given each row of the matrix, then the option and the screen.
- Given a real SGR wheel report, then `@sidebar_scroll` moves by 3 and the sidebar draws the new place within a second.
- Given a wheel over a work pane, then the option is unchanged.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-reader-test`, `test/tabrail-tab-drag-test`, `test/tabrail-dash-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
