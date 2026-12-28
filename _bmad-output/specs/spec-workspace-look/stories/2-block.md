---
title: 'The agents block at the top of the sidebar'
type: 'feature'
created: '2026-12-26'
status: 'in-review'
baseline_commit: '67edfa7'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-workspace-look/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** which chat needs Lynn shows only on its own row among 75 tabs (SPEC CAP-2).

**Approach:** under the header line (and the dashboard's row) a pinned block: a dim heading `AGENTS`, one line per chat (the mark of story 1, the tab's name, its state text with the time; a second dim line for a note such as `push blocked, 2 commits` where `@gate_wait` says so), ordered needs you, failed, working, done, idle, then a dim heading `PROJECTS` and the groups as today. The block takes at most a third of the pane's height (the rest is `+N more`) and none under 20 rows. Each line has a `Row::Agent(window)`: a left click switches to that tab and gives the keyboard to its Claude (the rule of `tabrail-jump`, `Tab::jump_pane`), a right click opens that tab's menu (`menu.rs`), the lines are pinned in `draw/pin.rs` so the scroll view (`draw/view.rs`) counts them in its pinned height, and `tabrail-nav` and the ghost are told the groups' rows only. A settings row `Agents list` (on, off; default on).

## Boundaries & Constraints

**Always:**
- Off, or a pane under 20 rows, the lines are byte for byte as today (the pinned tests), and the view, clicks, menus, drags and ghost agree with the lines drawn with the block on (a test for each, a scrolled list too).
- One entry per tab (a split tab: its winner, `Tab::record_pane`); a tab with no Claude is not listed.
- No new tmux call per redraw: the block comes from the frame's ask. Idle cost: `tabrail-perf-test 5 75` ABBA with the block on, no regression.
- Files under 100 lines (`draw.rs` is 118: the block is a sibling module); unit tests beside; real clicks through the outer server; README, AGENTS.md (the row type, the pitfall that a block line is a Row), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a drag of an entry; a second tab list that `tabrail-nav` walks; changing the groups' order.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Order | 12 chats of every class | needs you, failed, working, done, idle | N/A |
| Note | a chat with `@gate_wait` | a second dim line under it | N/A |
| Cut | 12 chats, a pane of 30 rows | at most 10 lines, `+N more` | N/A |
| Small pane | 18 rows | no block, today's sidebar | N/A |
| Click | on a chat's line | its tab is current, its Claude has the keyboard | N/A |
| Right click | on a line | that tab's menu | N/A |
| Scrolled | the group list scrolled by 10 | the block stays, the list scrolls | N/A |
| Off | `Agents list` off | byte for byte as before | N/A |
| Split | two Claudes in one tab | one entry, the winner | N/A |
| No Claude | a shell tab | not listed | N/A |
| Drag | a tab dragged | the block neither takes nor moves | N/A |

</frozen-after-approval>

## Code Map

- `src/draw.rs` (`screen`), `src/draw/pin.rs`, `src/draw/view.rs`, `src/draw/tree.rs`, `src/menu.rs`, `src/turn.rs`, `src/ghost.rs`, `src/drag.rs`, `src/model/tab.rs`, `tabrail-jump`, `tabrail-nav.awk`, story 1's class and marks.
- Tests: `src/draw/tests`, `test/tabrail-agents-block-test` (real clicks), the pinned sidebar tests.

## Design Notes (rulings of the spec chat, 2026-12-28; the frozen block above is untouched)

- **Layout, all pinned** (the scroll view's `top`): header blank, the dashboard's row, a dim `AGENTS`, one line per chat (mark, name, state text at the right; the shown tab's name in the `current` colour, bold), a dim note line under it (`   push blocked, 2 commits`) where `@gate_wait` says so, a dim `+N more` where the budget cuts, a dim `PROJECTS`, then the groups. `PROJECTS` takes the place of the blank line before the first group, only with a block; with none (no Claude tab, `agents off`, under 20 rows) the lines are today's byte for byte (the existing pinned tests, unedited, are the proof).
- **Budget:** `height / 3` lines for everything the block adds (both headings, entries, note lines, `+N more`); 20 rows give 6 lines, 19 none. An entry and its note go together or both into `+N more`, which counts chats, never lines.
- **Text** (`look/text.rs`, one function, pinned for every class): `status::status`'s text with its leading glyph and blank cut off (`● waits` gives `waits`, `✓ 2m` `2m`, `⚙ shell 1m` `shell 1m`, `…`/`✎` of a working chat gone with them); a waiting chat adds ` ` + `ago(now - @claude_at)` (the hook writes `@claude_at` whenever it enters a state: field 24; `@claude_since` is the turn's start, so a chat that worked 20 minutes and waited 1 must read `waits 1m`); none where `@claude_at` is empty, junk or in the future. A chat with an empty `@claude` has no text (never the shell's `⏱`/`✗`). The tab rows and the agents panel keep their text byte for byte.
- **Order:** needs you, failed, working, done, idle (the classes of story 1: not the panel's tiers, where done and failed are one and a seen done chat is not idle), within a class `@claude_waits` oldest first (none last), then window order.
- **Rows:** an entry's line and its note line are `Row::Agent(window)`; headings and `+N more` are `Row::Nothing`. `Screen.top` is the number of pinned lines drawn (every consumer reads it: the view, the drag code, `bare`), `Screen.below` the first row a dragged group's ghost may take. A press on an Agent line and a release on it is the click (`select-window`, then `select-pane -Z` of `Tab::jump_pane` where set); a release elsewhere moves nothing; Agent is no drop target (`unpin`: Nothing). Right click: the tab's menu with the chat section; on a heading or `+N more` the empty-space menu.
- **Settings:** row `Agents list` (key `agents`, on by default, appended seventh; `tabrail-settings` first goes to `-h 26`, the page test's cap to 24). The sidebar reads the file once per frame where a Claude tab exists (frame.rs), shared with the menu's read; no second read. Each test's own settings file gets `agents off` (`test/tabrail-test-lib-look`, sourced from the lib); a test that rewrites the file keeps it.
- **Not touched:** `draw.rs` does not grow (122 lines): `screen` keeps its eight parameters, a second function takes the block; `changes()` moves out as a pure move if needed. `tabrail-nav`, the hook, `status.rs` untouched. Perf is the spec chat's (`DASH=1`, plain, `CLAUDES=10 GATEWAIT=1`, block on and off).

## Tasks & Acceptance

**Execution:**
- [x] The block, `Row::Agent`, pin and view, click and menu, the settings row, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the lines, the rows and the effect of a click.
- Given every file, then none is over 100 lines.

## Implementation Notes

- Where each pin lives: order, budget, headings, rows, cells `src/draw/block/tests.rs` and `tests/{cells,rows,screen}.rs`; the text of every state `src/look/text/tests.rs`; the click `src/drag/tests/agent.rs`; the ghost, the drop and the floor `src/ghost/tests/block.rs`; the menu `src/menu/chat/tests/agent.rs` and `block/tests/rows.rs`; the settings row `src/settings/tests/{rows,page}.rs`; real mouse `test/tabrail-agents-block-test` (+ `-more`, `-note`).
- Deviations from the spec chat's plan, each for a reason found while building, told to the spec chat in the PR: (1) tests turn the block off with `TABRAIL_AGENTS=off` (`look::FORCE`, `test/tabrail-test-lib-look`), not with an `agents off` line in the settings file: three reviewers showed that a test rewriting the file drops the line, the block comes on mid-test and negative checks pass for nothing; (2) a click gives the keyboard to `Tab::chat`'s pane (a tab of one pane too), not `Tab::jump_pane`'s (empty for one pane): the window may remember the sidebar as its active pane and the matrix says "its Claude has the keyboard"; (3) `Screen.below`, the first row a dragged group's ghost may take, is the row under `PROJECTS` (`top + 1`); (4) no ghost shows over an entry's line and a drop there is a no-op for a tab and a group alike (a heading keeps the rule of any blank row: the last spot).
- The tree is as the spec chat's rulings left it: `PROJECTS` pinned and counted in the budget, taking the blank's place only with a block; `draw::screen` keeps its eight parameters (a shim for the unedited tests, `view::cut` and `pin::lines` too), `changes()` moved to `draw/diff.rs` with `draw::changes` as before; `draw.rs` 122 to 119 lines.
- Idle cost: the settings file is read once a frame and only where a Claude tab exists, shared with the menus' read (`Files::write` takes it); the block returns before it reads a tab where it is off or the pane is under 20 rows. Perf is the spec chat's.

## Review Triage Log

Three reviewers (blind 16 findings, edge-case 7, verification-gap 3 gaps and 4 others) and the advisor's pass on the readings. Duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Advisor: PROJECTS pinned or in the list: one answer | high | patch | pinned, in `top`, in the budget; `Screen.top`; asked and accepted in the readings |
| Advisor: the panel's tiers and the block's classes differ; time source | medium | patch | README says so; the time is `@claude_at` (the spec chat's correction), pinned with a long turn |
| Advisor: one pinned count on `Screen`; `bare()` must skip the pinned lines | high | patch | `Screen.top`, `Screen.below`; `bare` takes `i <= top`; pinned by the ghost tests |
| Blind: README, AGENTS.md, CHANGELOG untouched; stale module comments | high | patch | written; `look.rs`, `draw.rs`, `view.rs`, `Row::Agent` comments corrected |
| Blind and edge: tests that rewrite the settings file turn the block on; `-marks` `nofile` check | high | patch | `TABRAIL_AGENTS=off` from the lib, the file untouched by the lib; a test cannot turn it on by accident |
| Blind: perf with the block never measured | medium | patch | `TABRAIL_AGENTS= CLAUDES=10 GATEWAIT=1 test/tabrail-perf-test 5 75` in README and AGENTS.md |
| Blind: guards after per-frame work; text computed before its early return | medium | patch | cheap guards first, `text` returns before `status`; the double `status` call per chat stays (cheap, as story 1 noted) |
| Blind and edge: file sizes | low | patch | `page.rs` 101 to 100; `draw.rs` 119 (was 122); `menu.rs` unchanged at 100; the lib's 110 is the one `source` line the spec chat allowed |
| Blind and edge: click gives the keyboard by `Tab::chat`, not `jump_pane` | medium | noted | deliberate (Implementation Notes 2); told to the spec chat |
| Blind and gap: two Claudes (winner), a pane id that is no `%N`, a release on the entry's note line | medium | patch | `drag/tests/agent.rs`; the release on an entry's own other line is the click |
| Blind: block-on sweep of rows against lines at every offset | medium | patch | `with_the_block_on_every_row_is_the_line_drawn_beside_it_at_every_offset` |
| Blind and edge: a client of under 26 rows clips the settings page; popup height tied by hand | low | patch | README names it; `page.rs` reads `-h` from `tabrail-settings` and asserts the worst case fits |
| Blind: clicks on a note line and the `+N more` line unpinned in the shell | medium | patch | `tabrail-agents-block-test-note` |
| Blind: `+N more` does not say what is hidden | low | rejected | the order puts the least urgent last, so what is hidden is the idle end; the spec fixes the text |
| Blind: wait text decided by comparing `waits`; `waits 0s` | low | patch | decided by the kind `wait`; `0s` is true and stays |
| Blind: name measured in characters, not columns | low | noted | `chars().count()` as everywhere in the sidebar (README, Not seen) |
| Gap: the block ignores `Status marks` and no test notices | medium | patch | `Show::of` unit test, a shell check with `marks shapes` |
| Gap: the "byte for byte" case that compares the off draw with itself | low | noted | the other cases compare `screen_with` with `screen`; the proof is the unedited tests that call `screen` |
| Edge: a ghost over an entry previews a drop that the release cancels | medium | patch | no ghost over an entry's line (`ghost.rs over_entry`), a tab and a group let go there send nothing |
| Edge: the state text of a line can carry a control character (`@claude_took`) | medium | patch | `look/text.rs` filters it, pinned |

## Verification

**Commands:**
- `cargo test`, `test/tabrail-agents-block-test`, `test/tabrail-scroll-test`, `test/tabrail-reader-test`, `test/tabrail-tab-drag-test`, `test/tabrail-group-drag-test`, `test/tabrail-nav-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.

## Verification record

Builder, 2026-12-28, tree as pushed. `cargo test --offline`: 697 passed in the binary's unit tests (+7 of the other target, as before); `cargo build --release --offline` clean but for the one warning of `src/ci/open.rs` that was there. Mutants of every pin (`mut-look2.py` through `cargo test`): 75 Rust-level, 73 killed by the unit tests, 1 (`Show::of` given no `TABRAIL_AGENTS`) killed only through a shell test (`tabrail-gate-test-wait`, 4 FAIL), 1 equivalent (`ghost/group.rs place()`'s floor: every row above it reads Nothing after `unpin`, so the spot is the same at any of them); plus 2 shell-only mutants (the frame drawing no block, the menus given no settings file), both killed by `tabrail-agents-block-test`; one not run, the settings read gated on a Claude tab (same output, perf only). Real mouse: `tabrail-agents-block-test` 22 ok (a sidebar with no chat as the setting off draws it, 12 chats in 6 groups, the cut, the note line, `Status marks`, off, 19 and 20 rows, left and right clicks on an entry, a note line, a heading, `+N more`, a split tab's Claude pane, drags both ways with a control drag that does land, the scrolled list); `tabrail-settings-test` 26 ok. The wider shell run (one test at a time, the groups file's hash around each) and the perf ABBA are in the PR description and the spec chat's review: perf not run by the builder.
