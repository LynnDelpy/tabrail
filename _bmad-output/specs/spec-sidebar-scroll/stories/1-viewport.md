---
title: 'The sidebar is a window onto its list, kept on the current tab'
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

**Problem:** `draw::screen` ends in `lines.resize(height - 1, ..)`: with 75 tabs in 35 groups the rows below the pane are cut, unseen and unclickable (SPEC CAP-1, CAP-3, CAP-4).

**Approach:** `src/draw/view.rs` (new): `view(lines, rows, scroll, room) -> (lines, rows)` cuts the scrolling part (everything after the pinned top: `pin::top`'s lines, then the groups and tabs) at `scroll`, puts a dim `▲ N more` on its first line and `▼ N more` on its last where rows are out of view, and clamps `scroll` to the list. `frame.rs` reads `@sidebar_scroll` in the `display -p` it already makes (one field, `MARK` moves, the const assert holds) and passes it in. Where a sidebar is shown (`Wake::Again`, its first frame) and its current tab's row is out of view, it writes the offset that shows the tab with the least movement (its group's header too where both fit) and refreshes (`set -g @sidebar_scroll N`, then the `sidebar-refresh` buffer as `drag.rs`'s fold does); a tab in view moves nothing. Only that writes; a redraw never does.

## Boundaries & Constraints

**Always:**
- The cut is made inside `screen()` on `lines` and `rows` together, so `menu.rs`, `turn.rs`, `drag.rs` and the ghost read the screen as drawn and know no offset. A list that fits, or `@sidebar_scroll` unset or 0 with room for everything, is byte for byte what `screen` draws today (the unit tests that pin screens stay as they are).
- The offset is a tmux global option shared by every tab's sidebar; no extra tmux call per frame, no file.
- Files under 100 lines (`draw.rs` is 118: no line goes into it beyond the call); unit tests beside the module; README (the sidebar section), AGENTS.md (the option in the options list) and CHANGELOG with a `Check:` bullet.
- Synthetic names only; tests on throwaway servers, one at a time, her groups-file hash around each.

**Never:** a keyboard key, a scrollbar, a click on a marker, an auto-scroll while dragging, the dashboard's panels, a write of the option from a redraw, `tabrail-tmux restart` against her server.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Fits | list shorter than the room | as today, no marker | N/A |
| Top | 40 tabs, 24 rows, scroll 0 | list from its first line, `▼ N more` on the last scrolling line | N/A |
| Middle | scroll 10 | `▲ N more` first, `▼ N more` last, list from its eleventh line | N/A |
| End | scroll at the maximum | `▲ N more` only, the list's last line above the clock | N/A |
| Too far | scroll 500 or negative or `x` | clamped to the end or 0 | junk reads as 0 |
| Tiny | 3 or fewer lines of room | no marker, the cut as it is | N/A |
| Switch, out of view | current tab at line 30, view at the top | scroll shows it (and its header if both fit) | N/A |
| Switch, in view | current tab in view | `@sidebar_scroll` untouched | N/A |
| New sidebar | `tabrail-tmux restart`, a new tab | first frame shows the current tab | N/A |
| Fold | a group above the view folds | offset clamped to the shorter list | N/A |
| Click | scroll 10, press on screen row r | acts on the row drawn at r | N/A |
| Menu | scroll 10, right click on r | the menu of the row drawn at r | N/A |
| Drag | tab dropped on row r; group whose tree is cut at an edge | lands after the tab drawn there; no panic, no list longer than the pane | N/A |

</frozen-after-approval>

## Code Map

- `src/draw.rs` (`screen`, ends in the cut), `src/draw/pin.rs` (`top`, `below`: the pinned rows), `src/draw/tree.rs`, `src/frame.rs` (`HEAD`, `MARK`, `Source::ask` builds `screen`), `src/shown.rs` (`Wake::Again`), `src/model/tab.rs` (`current`), `src/turn.rs` (`clicks`: `rows.get(click.row)`), `src/menu.rs` (`write`: one file per screen row), `src/drag.rs` (`fold` writes `@sidebar_fold` and refreshes: the pattern), `src/ghost.rs`, `src/ghost/group.rs`, `src/ghost/tab.rs`.
- Tests: `src/draw/tests.rs`, new `src/draw/view/tests.rs`, `src/drag/tests`, `test/tabrail-reader-test`, `test/tabrail-tab-drag-test`, `test/tabrail-group-drag-test`, `test/tabrail-nav-test` (compares the walk with the sidebar's rows: it runs where the list fits), `test/tabrail-perf-test`. `test/tabrail-test-lib` is 109 lines: a helper goes in a sibling file.

## Tasks & Acceptance

**Execution:**
- [ ] `draw/view.rs` and its tests, `frame.rs` (the field), the follow in the shown sidebar's first frame, ghost and drag tests with a scrolled and a cut list, a shell test with 40 tabs on a throwaway server (option set from the shell, a real click, a real right click, Alt+Down), README, AGENTS.md, CHANGELOG with the `Check:` bullet (60 tabs: scroll with `tmux set -g @sidebar_scroll 10` on a test server, or after story 2 with the wheel).

**Acceptance Criteria:**
- Given each row of the matrix, then the lines and rows drawn, and the marker counts equal the rows out of view.
- Given a list that fits, then `screen()` output is unchanged byte for byte.
- Given a switch to a tab out of view, then it is on screen afterwards and the option holds the offset that put it there; given one in view, then the option is untouched; given ten seconds of ticks, then it is untouched.
- Given the view scrolled by 10, then a click, a right click, a fold click and a drop act on the row drawn there.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-reader-test`, `test/tabrail-tab-drag-test`, `test/tabrail-group-drag-test`, `test/tabrail-nav-test`, `test/tabrail-tree-drag-test`, `test/tabrail-perf-test 5 75` (ABBA against the release tip) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
