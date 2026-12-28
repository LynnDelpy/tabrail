---
title: 'The agents block at the top of the sidebar'
type: 'feature'
created: '2026-12-26'
status: 'in-progress'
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
- [ ] The block, `Row::Agent`, pin and view, click and menu, the settings row, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the lines, the rows and the effect of a click.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-agents-block-test`, `test/tabrail-scroll-test`, `test/tabrail-reader-test`, `test/tabrail-tab-drag-test`, `test/tabrail-group-drag-test`, `test/tabrail-nav-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
