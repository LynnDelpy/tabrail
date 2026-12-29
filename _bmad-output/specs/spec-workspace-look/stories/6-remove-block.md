---
title: 'Remove the agents block'
type: 'feature'
created: '2026-12-29'
status: 'in-review'
baseline_commit: '631925b'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-workspace-look/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** look story 2 pinned an `AGENTS` block and a `PROJECTS` heading at the top of the sidebar, on by default. Lynn does not want it (2026-12-29): the chats belong in the groups and on their tabs as before, and the list of chats is the dashboard's agents panel already. SPEC CAP-2 is retired.

**Approach:** remove the block, not hide it. The sidebar draws the lines of release 2026-12-24 again, the blank line where `PROJECTS` stood, and nothing in the code, the settings page, the tests or the docs knows a block.

## Boundaries & Constraints

**Always:**
- Gone: `src/draw/block.rs` and its tests, `Row::Agent` in every arm (`drag.rs`, `drag/tests/agent.rs`, `ghost.rs`, `ghost/group.rs`, `ghost/tests/block.rs`, `draw/pin.rs`, `menu.rs`, `menu/chat.rs`, `menu/chat/tests/agent.rs`), `block::Show` and the second draw function (`screen_with`) and what only they carried (`Screen.top` and `below` back to what `pin::below` says where the block was their only user), `look::AGENTS`, `look::agents` and `look::FORCE` (`TABRAIL_AGENTS`), the settings row `Agents list` and its tests, `test/tabrail-agents-block-test` and its `-more` and `-note`, the `TABRAIL_AGENTS` lines of `test/tabrail-test-lib-look` and `test/tabrail-perf-test-claude`, every README, AGENTS.md and CHANGELOG line that describes the block or its setting. `look/text.rs` goes too if nothing but the block read it (grep first; the agents panel keeps what it uses).
- Kept: story 1's classes and marks and the `Status marks` row, the palette key `failed`, themes, notifications, the done switch and the right-click menu of a Claude tab (a `Row::Tab` menu, untouched).
- The settings popup is one row shorter: `tabrail-settings`'s `-h` and its page test follow the page, no row of slack added.
- A settings file that still has `agents off` or `agents on`, or an environment with `TABRAIL_AGENTS`, changes nothing and breaks nothing (an unknown key is kept as it is when the page writes the file).
- The pre-block pinned draw tests (`draw/tests.rs`, `tree/tests`, `pin/tests`, `view/tests`, `tabrail-reader-test`, `tabrail-tree-test`, `tabrail-nav-test`) pass unedited except where they named the block; add one test: 12 fake Claude tabs in 6 groups on a pane of 40 rows draw no `AGENTS`, no `PROJECTS` and the blank line before the first group.
- Files under 100 lines; README, AGENTS.md and CHANGELOG (a `Removed:` line and a `Check:` bullet: the sidebar as before, `Agents list` gone from Alt+i).

**Never:** a setting that brings the block back, a stub left for it, a change to the state machine, the agents panel or the dashboard, a new row or glyph in the sidebar.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Claude tabs, 40 rows | 12 chats in 6 groups | header, dashboard row, blank, groups: no AGENTS, no PROJECTS | N/A |
| Old file | `agents off` line in the settings file | ignored, kept on a write | N/A |
| Old env | `TABRAIL_AGENTS=off` | ignored | N/A |
| Click on the first group's row | as before | folds it | N/A |
| Drag a tab to the top | as before | lands first in the first group | N/A |
| Settings page | Alt+i | no `Agents list` row, all others and their keys as before | N/A |

</frozen-after-approval>

## Code Map

- `src/draw.rs`, `src/draw/pin.rs`, `src/draw/block*`, `src/frame.rs` (the settings read of the block), `src/drag.rs`, `src/ghost*.rs`, `src/menu.rs`, `src/menu/chat.rs`, `src/look.rs`, `src/look/text.rs`, `src/settings/rows.rs`, `tabrail-settings`.
- Story 2's own notes (`stories/2-block.md`) list where each pin lives; remove those, keep the rest.
- Perf is the spec chat's: plain at 75 tabs must be no worse than before the removal.

## Implementation Notes

- **Reverted to the files before story 2, byte for byte** (nothing changed them after it; `git diff 4c7af29 HEAD` on them is empty): `drag.rs`, `drag/tests.rs`, `draw/pin.rs`, `draw/view.rs` (`cut` is the real function again, no `cut_at`), `draw/view/tests/sweep.rs`, `frame.rs`, `ghost.rs`, `ghost/group.rs` (`pin::below` again), `ghost/tests.rs`, `menu.rs`.
- **Deleted:** `draw/block.rs` and its four test files, `drag/agent.rs` and `drag/tests/agent.rs`, `ghost/tests/block.rs`, `menu/chat/tests/agent.rs`, `look/text.rs` and its tests (nothing but the block read `text::text`: grep empty), the three `tabrail-agents-block-test*` shell tests.
- **Edited by hand:** `draw.rs` (the pre-block `screen`, no `Screen.top`/`below`; story 3's colour module stays and `changes` stays in `draw/diff.rs`), `menu/chat.rs` (`read` reads the settings file itself once a write again; `Row::Tab` only), `look.rs` and `look/class.rs` (story 2's diff reversed), `settings/rows.rs` (11 rows), `tabrail-settings` (`-h 29`), the perf harness (`rows()` and the `TABRAIL_AGENTS` notes out, `CLAUDESTATE` kept), `test/tabrail-test-lib-look` (only the colour unset is left), README, AGENTS.md, CHANGELOG (`Removed:` and `Check:` in 2026-12-30; the 12-28 entries are not rewritten).
- **New pins:** `draw/tests/chats.rs` (12 chats, 6 groups, 40 rows, with and without a dashboard: no `AGENTS`, no `PROJECTS`, the blank first line, the first group right after), `settings/tests/file.rs` (a file with `agents off` and `agents on` keeps both on a write, every row reads as without them), the page test is now `==` (27 lines and the border in `-h 29`: no slack), and `test/tabrail-chats-test` (a real sidebar of 40 rows, 12 chats, `agents on` in the file and `TABRAIL_AGENTS=` set empty in the environment, the way the block was switched on, which `off` or unset could not show: no block, each chat once, a click folds and unfolds the first group, a chat dragged to the top lands first in it).
- Forks: none; the spec chat accepted the six readings (reverts, `read`, settings, the two new tests, the harness, docs).

## Review Triage Log

| # | Source | Finding | Verdict |
|---|--------|---------|---------|
| 1 | advisor | no test of "drag a tab to the top" with chats on screen | fixed: a drag in `tabrail-chats-test` |
| 2 | advisor, gap 1 | `-h 30` survives (`<=`) | fixed: `==`, the page is 27 lines |
| 3 | advisor, blind 1, edge 2 | AGENTS.md "its block run is the plain run" | fixed |
| 4 | blind 2, edge 3, gap 3 | `draw/diff.rs` comment names `block.rs` | fixed |
| 5 | blind 3 | `chats.rs` comment says pane count for field 19 | fixed |
| 6 | blind 4 | CHANGELOG says the block is look story 2 | fixed: "added by look story 2" |
| 7 | blind 5 | blank sub-assert is the header's when there is no dashboard | message says so |
| 8 | blind 6 | two blank lines in `settings/tests/file.rs` | fixed |
| 9 | gap 4 | fixtures of `chats.rs` might not be chats | fixed: `claude_any` count asserted |
| 10 | gap 6 | settings shell test does not look for the row | fixed: `Agents list` absent in the first check |
| 11 | gap 5 | `chat::read`'s "no Claude tab, no file read" is unpinned | left: as before story 2, needs a loader seam |
| 12 | gap 3 | the literal `TABRAIL_AGENTS=off` is not run | left: unset and empty are the cases; nothing reads the variable (grep) |
| 13 | edge 1, gap 10 | CHANGELOG 12-28 still describes the block and `Agents list` | left: shipped history, the story says not to rewrite; the spec chat decides |
| 14 | edge 4 | `draw.rs` line 4 still says Mocha or `TABRAIL_PALETTE` | left: stale since story 3, not this story's |

## Verification record

- Frozen block (lines 14 to 45) sha256 prefix `5247a6e6450e94d0`, unchanged. Checks before the push: the ten reverted files empty against `4c7af29`, `grep -rn 'text::text\|look::text' src` empty.
- `cargo test --offline` 721 + 7; `cargo build --release --offline` clean but the old `legend` warning.
- Shell tests one at a time with the groups file's hash the same around each: chats 5, settings 30, reader 34, tree 18, nav 40, menu 45, menu-chat 25, gate-menu 24, claude 10, hub 11, osc 15, dash-agents 37, dash 35, dash-row 12, perf-mem 16, jump 17, jump-pane 20, split 15, shown 17, args 11, notify 31, group-drag 24, tree-drag 5, tab-drag 47, keys 13, panes 31, panes-menu 6. The spec chat runs the full suite and perf.
- Mutants on the real files: popup `-h` 30 and 28, blank before a tree `> 0` and `> 2`, the agents row back, a write that drops an `agents` line or the first line: killed by the Rust tests; the blank before a tree `> 0` also by `tabrail-chats-test`. One survivor: the blank after the last tree `> 1` to `> 2`, a pre-block line no pinned test covers.
- Scrub of the added lines: no hit; files under 100 lines but `test/tabrail-test-lib`, which was 110 before this story.
