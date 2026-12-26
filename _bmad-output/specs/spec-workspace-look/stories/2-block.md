---
title: 'The agents block at the top of the sidebar'
type: 'feature'
created: '2026-12-26'
status: 'ready-for-dev'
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

## Tasks & Acceptance

**Execution:**
- [ ] The block, `Row::Agent`, pin and view, click and menu, the settings row, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the lines, the rows and the effect of a click.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-agents-block-test`, `test/tabrail-scroll-test`, `test/tabrail-reader-test`, `test/tabrail-tab-drag-test`, `test/tabrail-group-drag-test`, `test/tabrail-nav-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
