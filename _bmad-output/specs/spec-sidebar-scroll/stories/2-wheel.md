---
title: 'The wheel scrolls the sidebar'
type: 'feature'
created: '2026-12-24'
status: 'done'
baseline_commit: '2643e2394d2f84745a53a55443f82e89f4457c47'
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
- [x] The probe (a real wheel report reaches the sidebar: written into the story's notes), the event and its read, the turn's sum and write, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (wheel over the sidebar with more tabs than rows; `▼ N more` falls as the list moves).

**Acceptance Criteria:**
- Given each row of the matrix, then the option and the screen.
- Given a real SGR wheel report, then `@sidebar_scroll` moves by 3 and the sidebar draws the new place within a second.
- Given a wheel over a work pane, then the option is unchanged.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-reader-test`, `test/tabrail-tab-drag-test`, `test/tabrail-dash-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

- **The probe (first).** On a throwaway server with tabrail's own bindings, a pane marked `@sidebar` that had asked for mouse reporting as the sidebar does (`\e[?1002h\e[?1006h`, `cat -v` behind `stty -icanon -echo`), and real SGR reports sent through the outer server: tmux 3.8 hands the wheel to the pane, so **no binding was added**. Received, column made pane-relative (40 sent, 13 read): `64;13;3M` and `65;13;3M` plain, and `69`, `68`, `72`, `80` (shift, meta, ctrl bits added) as sent, `66` and `67` (tilts) as sent; the release `65;…m` never arrives. Why: tmux's `WheelUpPane` default (`list-keys -T root`) is `if -F "#{||:#{alternate_on},#{pane_in_mode},#{mouse_any_flag}}" send-keys -M, else copy-mode -e`, and `WheelDownPane` is unbound, which goes to the pane under the pointer as any unbound mouse key does. `tabrail-mouse.tmux` and `tabrail-mouse-mod.tmux` bind no Wheel key (a config that rebinds one is where a wheel that does nothing would come from: the CHANGELOG's Check says how to look). So the sidebar must drop the modified reports itself. A work pane that asked for no mouse is the other branch: `WheelUpPane` puts it in copy mode, `WheelDownPane` goes nowhere (the shell test cancels the mode).
- **Shape.** `Event::Wheel(bool)` (true up) is its own event: `input::wheel` reads only plain 64 and 65 pressed with three numbers (the `m` release, every modifier and the tilts are none), `input::report` is what `read_clicks` sends (a `Click` first, else a wheel). `Tmux::notches: i32` sums the notches (down +1); control.rs stays at its 100 lines by merging its imports. `draw::view::cut` now returns `View { at, max, moved }` (new `draw/view/wheel.rs`) and `Screen.moved` became `Screen.view`: the frame knows the offset it was drawn from (the option clamped, or where the follow put it) and the last offset there is (0 where the list fits), so the wheel clamps with the bounds `cut` clamped with. `View::step(notches)` is `at + 3 * notches` clamped to `0..=max`, none where it equals `at`: a list that fits, an end, a net of zero. Always from the offset as drawn: a raw `500` at the end is the end, a notch up from it writes `max - 3`.
- **The turn.** `turn/wheel.rs` (`impl Loop`): after the turn's clicks, `step` on the frame on screen, nothing while `self.drag` is some (a press in the same read has started one by then) or `self.menu_open` is (a right press waits for its menu, whose files name the rows on screen), then `frame::scroll_to` (`set -g @sidebar_scroll N`, then `drag::REFRESH`: the follow's own two lines, moved into one function) writes once for all the notches of the turn. A turn of notches alone (`calm`, as one of moves alone) asks tmux for no frame; the write's `%paste-buffer-changed` redraws every sidebar. `step` moves the frame's own `view.at` to the written offset, so a notch that comes before that redraw counts from it (two fast notches would otherwise both write the first place). A hidden sidebar's notches are dropped in the `!shown` reset of `turn` (a notch that reached a tab while it was being hidden must not scroll it when it is shown again). `turn.rs` stays at 100 lines (one import merged).
- **Bug found by its own test:** `then_some(n[0] == 64)` evaluates `n[0]` eagerly, so an empty report would have panicked the sidebar; `then(|| …)`.
- **Matrix rows to tests.** Down, Up, Ends, Fits, Burst, Drag, Modifier: `draw/view/tests/wheel.rs` (the step on the real view `cut` reports, a pinned dashboard row too), `turn/wheel/tests.rs` (the frame's view moved, a drag, no frame, a net of zero), `input/tests.rs` (the report); the same rows on a real server in `test/tabrail-scroll-test-wheel` with values no write can give (`500`, `x`: `show -gv` cannot tell a rewrite of the same value), the first notch read 0.5 s after it (the write's own refresh, not the 1 s tick), the modifier notches both ways (69 73 81 68 72 80), a left press held on the current tab's row and a right press waiting for its menu. Other tab: the same file (a notch, then a switch to t05, in view: same offset, same lines). Work pane: the same file (two down and one up over the work pane's column: the option is unchanged, and the one up must have put the pane in copy mode, which shows the report was delivered).
- **Verification (tree at the commit before this record, the release tip merged in):** `cargo test` 574 + 7 (559 + 7 before; 15 new: 8 in `draw/view/tests/wheel.rs`, 5 in `turn/wheel/tests.rs`, 2 in `input/tests.rs`), no warning of mine. One at a time, her groups hash `d42e44bd9c47` the same around each, no FAIL: `tabrail-scroll-test` 38 (24 + 14 wheel checks), `tabrail-reader-test` 34, `tabrail-tab-drag-test` 47, `tabrail-group-drag-test` 24, `tabrail-dash-test` 35, all on the build after the review patches; `tabrail-tree-drag-test` 5, `tabrail-shown-test` 17, `tabrail-nav-test` 40, `tabrail-subgroup-test` 18 on the build before them (the patches changed the turn's guard and a name). `tabrail-perf-test 5 75`, ABBA against the release tip (head, base, base, head), switch median/max 34/51, 34/63, 37/98, 28/46 ms, idle 0.70, 0.70, 0.75, 0.70 %, PSS 52.3, 52.4, 52.5, 52.3 MiB: no regression. The scrolled path, once each in a 30-row pane (a temporary copy of the perf test with the pane's height and the readiness check cut to tab 1, not committed; the list scrolls and a switch out of view follows): head switch 37/178 ms, idle 0.70 %, PSS 50.3 MiB; base 41/87 ms, 0.68 %, 50.3 MiB. A single run each: the idle is the same, the one max above the base's is a sample, not a trend. Her groups hash the same around every perf run. Scrub of the added lines (368) against her real GitHub and cluster names and the personal patterns: 0 hits; the frozen block's hash unchanged (`d9642b9c4bb1`); `control.rs` and `turn.rs` at 100 lines (an import line merged in each), `draw.rs` 118 and `main.rs` 100 as at the baseline, every new file under 62.
- **Reading to accept or reject:** the guard is `self.drag` **or** `self.menu_open`, one more than the frozen "no wheel while a drag is on": a notch between a right press and its release moved the offset and rewrote the menu files, so the menu opened for a row other than the one pressed (the edge-case reviewer's finding, a real right press in the shell test). A notch that arrives on the turn a tab is shown again (`Wake::Again`) is dropped with the rest of the `!shown` reset.
- **Not run:** a wheel with her real list, a second session with its own current tab (the option is global), a real terminal's modifier wheel (the modifier reports are sent by hand), a wheel over an open menu or a dashboard panel (the panels' own wheel code was not touched), the mutants (the spec chat's).

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round, over the diff of `src`, `test` and the three docs.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| README and CHANGELOG say the wheel does nothing "while a mouse button is held"; the guard is `self.drag`, which `drag::left` sets only for a left press on a tab or group row (blind, edge, gap) | medium | patch | the claim was wider than the code, as the spec's own wording is (`self.drag` is some); README and CHANGELOG now say a tab or group held, or a right press waiting for its menu |
| a notch while a right press waits for its menu: the option moves and the menu files are rewritten for the new rows, so the release opens the menu of the row now under the pointer, not the one pressed (edge) | medium | patch | `held = drag \|\| menu_open` in `Loop::wheel`; a real right press, a notch and the release in the shell test (the 4 stays) |
| no test that a notch costs nothing the wheel did not ask for: `scroll_to` without its `REFRESH` redraws on the 1 s tick and every check reads after 1.1 s (gap) | medium | patch | the first down-notch check reads 0.5 s after the report |
| the work-pane check passes if the report lands nowhere, or if a symmetric misrouting cancels itself (one notch each way) (blind, gap) | medium | patch | two notches down and one up: a misrouted pair makes 13, and the one up must have put the pane in copy mode (`pane_in_mode` 1), then it is cancelled with no `2>/dev/null` |
| modifier check: label order wrong, meta-up and ctrl-up (72, 80) never sent through the real server (blind) | low | patch | 69 73 81 68 72 80, label fixed |
| no wheel test with a pinned dashboard row (`top` > 0) (blind) | low | patch | `draw/view/tests/wheel.rs`: max one more than without it (the blank under the row is a line of the list), the end shows t40 under the dashboard's row |
| the pending offset: `turn/wheel.rs` moves `Screen.view.at` after the draw, documented only on `step`; `scroll_to` ignores the replies (blind) | low | patch | documented on `View.at`; a lost hub leaves a frame the next turn replaces (every frame reads the option), so no state to keep in `Loop` |
| the sign flips between layers (`Event::Wheel(up)`, down-positive sum) and five things are named `wheel` (blind) | low | patch | the counter is `Tmux::notches` (down positive, said on the field); the event and `View::step` keep the names of their layers |
| the README gives no hint where a wheel that does nothing comes from (blind) | low | patch | one clause: `tmux list-keys -T root \| grep -i wheel`; what her own config binds is not written into the public repo (the report to the spec chat has it) |
| AGENTS.md says the wheel has `m` release in one place and "a press only" in another (blind) | low | patch | the SGR list reads "64 and 65 the wheel up and down, a press only": the text of the AGENTS.md edit this story requires, not a new clause |
| "several notches in one turn are one write" pinned by no test: `Tmux::keep` cannot be built without a hub, and a count of `set` commands needs a tmux stub (blind) | low | dismiss | the sum is one line (`keep`), `step(5)` is one move in the unit test, the shell burst proves the notches add; a stub counting writes is more than a direct fix |
| a hidden sidebar's queued notches are dropped by a line no test pins (gap) | low | dismiss | the line is one more item of the `!shown` reset; the race (a notch in the milliseconds of a switch) needs a seam in `Loop::turn` and a nondeterministic shell test; tmux sends no wheel to a hidden pane |
| a window of 4 lines or fewer: markers hide rows and a 3-line notch skips them (edge) | low | dismiss | a pane with 2 visible rows; 3 lines a notch is the spec's one constant, and the fix needs the window height in `View` |
| a notch while the sidebar wrongly believes it is hidden wakes nothing, as a click does (edge) | low | dismiss | the window is the milliseconds before the switch's note arrives; the next note ends it, and the notch is dropped with the `!shown` reset |
| a resize or lost hub turn leaves a notch for a calm turn on the old frame's size (edge) | low | dismiss | the same path the calm clicks take; a clamp by the old `max` is read again by the next frame, which the write's refresh brings at once |
| `turn/wheel/tests.rs` builds a `Tab` from raw field indices, a copy of `world.rs` (blind) | low | dismiss | a third copy of a pattern the ghost tests have twice; sharing it widens `world.rs`'s visibility across modules: a refactor nobody asked for |
| `input::wheel` re-parses the fields `click` parsed; a junk field is dropped silently (blind) | low | dismiss | the same tolerance `click` has; one more parse of three numbers per mouse report |
| the global offset: a wheel in one session scrolls another session's shown sidebar (blind) | low | dismiss | decided in story 1 (global option, a per-session `set -t` if two sessions show); README says "shared by every tab's sidebar" |
| `src/draw.rs` is 118 lines (edge) | low | dismiss | the same 118 as at the baseline; the story's criterion holds for what it adds: `control.rs` and `turn.rs` are at 100, `main.rs` untouched |

