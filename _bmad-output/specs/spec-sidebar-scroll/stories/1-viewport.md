---
title: 'The sidebar is a window onto its list, kept on the current tab'
type: 'feature'
created: '2026-12-24'
status: 'done'
baseline_commit: '7f0cba31f49724436bd6690cb48949bb9b1ed18b'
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
- [x] `draw/view.rs` and its tests, `frame.rs` (the field), the follow in the shown sidebar's first frame, ghost and drag tests with a scrolled and a cut list, a shell test with 40 tabs on a throwaway server (option set from the shell, a real click, a real right click, Alt+Down), README, AGENTS.md, CHANGELOG with the `Check:` bullet (60 tabs: scroll with `tmux set -g @sidebar_scroll 10` on a test server, or after story 2 with the wheel).

**Acceptance Criteria:**
- Given each row of the matrix, then the lines and rows drawn, and the marker counts equal the rows out of view.
- Given a list that fits, then `screen()` output is unchanged byte for byte.
- Given a switch to a tab out of view, then it is on screen afterwards and the option holds the offset that put it there; given one in view, then the option is untouched; given ten seconds of ticks, then it is untouched.
- Given the view scrolled by 10, then a click, a right click, a fold click and a drop act on the row drawn there.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-reader-test`, `test/tabrail-tab-drag-test`, `test/tabrail-group-drag-test`, `test/tabrail-nav-test`, `test/tabrail-tree-drag-test`, `test/tabrail-perf-test 5 75` (ABBA against the release tip) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

- **Shape.** `src/draw/view.rs` (84 lines): `Scroll { at, follow }` goes into `draw::screen` (one more argument, the seven call sites changed, the four pinned-screen tests' expectations untouched), `cut(lines, rows, tabs, (room, width), scroll)` replaces the old `lines.resize` and returns the lines before the clock, the rows (`rows[0]` stays the dummy: row r is line r-1, so after a cut `rows.len()` is exactly the pane's height) and the offset the follow moved to; `Screen.moved` carries it out. `visible(s, n, w)` is the one place that says which list lines show as rows, and the cut and the follow both use it, so a tab under a marker is out of view for both. A marker's row is `Row::Nothing`, as a blank line's is: a click on it does nothing and its menu is the blank-space one. `draw.rs` stays 118 lines (the three `pub mod` on one line, one new `Screen` field). Outside view.rs: `pin::lines(tabs)` (the pinned line count), `ghost::bare` (below), `const SCROLL` beside `MARK` in frame.rs, and the lit header made optional in `ghost/tab.rs` and `ghost/group.rs`.
- **The follow** is decided in `Source::ask` (frame.rs): `Source.follow` is true at start, set by `Wake::Again` and cleared only when a frame is returned (a resize turn that returns none keeps it). It rides into `screen` with the offset read from the `display -p` the frame already makes (`@sidebar_scroll`, `HEAD`'s sixth field, `MARK` 6); the cut finds the least offset that shows the current tab (and its group's header where both fit; ties go to the smaller offset) and draws with it, so the frame is right at once, and `ask` then writes `set -g @sidebar_scroll N` and the `sidebar-refresh` buffer (`drag::REFRESH`, now `pub(crate)`). Nothing else writes the option, no extra tmux call per frame.
- **Read the spec one way (decisions for the spec chat):** (1) the list ends at its last row, not at the blank the draw adds after the last tree: "fits" means no row falls below the room, so a list whose last row sits on the pane's last line is not cut for the blank, and at the end the last row is right above the clock ("the list's last line above the clock"). (2) A window of three lines or fewer (the matrix's "Tiny") has no marker and still honours the offset; the follow agrees with it. (3) A current tab with no row (the pinned dashboard, a tab in a folded group) moves nothing; a tab drawn twice (Default's hand-written line) is in view while one copy shows. (4) "In view" excludes the line a marker stands on: Alt+Down from the last visible tab scrolls one line.
- **Ghost.** Group drags read the rows through `ghost::bare`: each scroll marker's row (a `Row::Nothing` whose line is not blank) is handed on as a tab of no id, beside which `level.rs` offers no level, so a group is never offered the top level on the row under `▲` or next to `▼` where rows lie hidden, and the blank line that goes with a dragged top-level tree is never a marker's (the `▼` stays under the last row shown, its count still true: the rows below stay hidden). The lit header of the receiving group is optional now in `ghost/tab.rs` and `ghost/group.rs`: where it is scrolled off the ghost is still drawn. Clicks, menus and tab drags read a marker's row as a blank one.
- **Tests.** Unit: `draw/view/tests.rs`, `tests/sweep.rs` (every height from 6 to 57 and every offset: the markers' counts plus the rows on screen equal the rows of the list, every row beside the line drawn for it), `tests/follow.rs` (every current tab at every offset on five heights against an oracle that reads the rendered text: on screen, by the least, header where both fit), `ghost/tests/scrolled.rs` and `scrolled/groups.rs` (click, fold click, menu, tab drop with the ghost asserted to show, group drag over every row and column at every offset: no panic, never longer than the pane, the marker kept, no level beside a marker, the ghost where a header is scrolled off). Shell: `test/tabrail-scroll-test`, `-follow` (40 tabs, real clicks, real right click, real drag, Alt+Down, a new tab, a restart).

- **Verification (tree at the commit before this record):** `cargo test` 559 + 7 (534 + 7 before; 25 new: 18 in `draw/view`, 7 in `ghost/tests/scrolled`), no warning of mine. One at a time, her groups hash `d42e44bd9c47` the same around each, no FAIL: `tabrail-scroll-test` 24 (new, with `-follow`), `tabrail-tab-drag-test` 47, `tabrail-group-drag-test` 24, `tabrail-tree-drag-test` 5, `tabrail-reader-test` 34, `tabrail-nav-test` 40, `tabrail-shown-test` 17, `tabrail-subgroup-test` 18, `tabrail-dash-test` 35 (all after the review fixes), `tabrail-ensure-test` 3 (before them). Perf, `tabrail-perf-test 5 75`, ABBA against the release tip 7f0cba3 (load average 3 to 7): switch 40 and 33 ms against 34 and 33, idle 0.77 and 0.70 % against 0.72 and 0.73, PSS 52.2 and 52.3 MiB against 52.6 and 52.5: no regression (the 75 tabs fit the test's pane, so it times the list that fits). Red before green, one run each: the marker kept while a cut tree is dragged (`ghost/group.rs`'s old blank rule), the ghost where a header is scrolled off, no level beside a marker. Scrub of the added lines against her real names: 0 hits; frozen block identical (`dcd25463cab6`); every file under 100 lines but `draw.rs` (118, as before) and `main.rs` (100, as before).
- **Not run:** the whole suite and the mutants (the spec chat's), a real wheel (story 2), her real list, a second session with its own current tab.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round, over the diff of `src`, `test` and the three docs.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a marker's row is `Row::Nothing`, which `ghost/level.rs` reads as a blank row: a group dragged onto the row under `▲` or next to `▼` is offered the top level and lands last at top level, not where its ghost shows (blind, edge, gap) | medium | patch | `ghost::bare` hands a dragged group's code each marker's row (a `Nothing` whose line is not blank) as a tab of no id, beside which no group shows; `no_level_is_offered_on_or_beside_a_marker...` is red without it (one run) and `ghost/group.rs`'s own guard for the blank after a tree is no longer needed |
| the `▼` marker floats mid-screen with blank rows under it while a cut tree is dragged (blind) | low | dismiss | the tree's rows are taken out as for any group, the marker stays under the last row shown and its count is still true (the rows below stay hidden); `a_tree_cut_by_the_down_marker_keeps_the_marker` pins it |
| a ghost is never asserted to show on a scrolled frame (gap) | medium | patch | `scrolled.rs` asserts `Some` and a reverse-video line at the pointer's row for every tab drag with a tab or header above the pointer |
| no ghost at all where the receiving group's header is scrolled off (gap, blind) | medium | patch | the lit header is optional in `ghost/tab.rs` and `ghost/group.rs` (`?` became `if let`); two tests, red before |
| a follow lost to a width resize on the first turn is not exercised (gap, blind) | medium | patch | `tabrail-scroll-test-follow` sets `@sidebar_width 30`, then a switch to t40: the pane is resized and the follow outlives that turn |
| `read` turns an overflowing number into 0, the README says past the end is the end (blind, edge) | medium | patch | all-digit text that does not parse is `usize::MAX`; a test |
| my shell check expected the drop after t12; the ghost reads the list without the dragged tab, so after t13 (edge) | medium | patch | expectation and label corrected (the unit oracle always read it so) |
| follow flag spent on a frame whose tab list came back empty (edge) | low | patch | `self.follow &= tabs.is_empty()` |
| the marker rule written twice, `pin::lines` called twice (blind) | low | patch | `cut` asks `visible()` for where the rows stop, one `top`; `pin::top`, `below` and `lines` each counting the dashboard stay: draw.rs may not grow |
| test gaps: dashboard with markers, a pane of one to six lines, a narrow pane, a subgroup's header in `follow` (blind) | low | patch | `sweep.rs` two tests, `follow.rs` one |
| `scrolled.rs` was 101 lines, a double blank line in `tests.rs` (blind, edge) | low | patch | split to `scrolled/groups.rs` (80 and 77 lines) |
| README Files table lacks `draw/view.rs` and its tests; a trailing period; the wheel described as shipped (blind) | low | patch | the row, the period, `By hand: ...` |
| AGENTS.md has no pitfall that a marker's row is `Row::Nothing` (blind) | low | defer | a fix edits agent-context files; one entry in `deferred-work.md`; AGENTS.md carries only the option's own text |
| the CHANGELOG Check is one run-on bullet with no way to build the server (blind, edge) | low | patch | rewritten for her real list, the throwaway server is `./test/tabrail-scroll-test` |
| `Default::default()` at seven call sites, a magic `MARK - 1` (blind) | low | patch | `Scroll::default()`, `const SCROLL` |
| a follow lost where `tabrail-act new` sets the group a command after the window exists (blind) | low | dismiss | two back-to-back tmux calls against a sidebar that must be started by the ensure hook and attach first: timing only, no test can make it fail; the tab then shows under Default, as it always did |
| other ways the current tab leaves the view (the tab's menu, a drag) are not followed (blind) | low | dismiss | the spec: "only a change of the current tab moves the view"; README says so |
| a current tab in a folded group has no row, so nothing scrolls (blind) | low | dismiss | no row to show; README says so; a question for the spec chat (scroll to the folded group's header) |
| `@sidebar_scroll` is global, the lists are per session: a follow in one session moves the others (blind, edge) | low | dismiss | the spec: one global option shared by every tab's sidebar, as `@sidebar_fold` is; a question for the spec chat |
| a tab character in `@sidebar_scroll` shifts the fields (edge) | low | dismiss | the option is written by tabrail with a number only; `@sidebar_fold` and `@tabrail_groups`, read in the same query, have the same exposure |
| two fast switches land in one batch: `Wake::Shown`, no follow; another sidebar's late `set -g` can leave the current tab under a marker with the follow spent (edge) | low | dismiss | timing only: a sidebar hidden at any look gets `Wake::Again` from `Shown::wait`'s loop, and the late write needs two shown sidebars of two sessions; a question for the spec chat beside the global option |
| `draw::screen` takes eight arguments; the tab builder is copied again in two test files (blind) | low | dismiss | clippy is not used in this repo; every test module here keeps its own builder |
| `REFRESH` is `pub(crate)` and the set-plus-refresh pair exists twice (blind) | low | dismiss | two lines, one constant |
| fixed `settle` and `sleep 10` in the shell tests, long check lines (blind) | low | dismiss | the neighbours' style; the ten seconds are the point of that check |
| the Check says 40 tabs, the story's text 60 (edge) | low | dismiss | the text was an example |

