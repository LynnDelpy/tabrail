---
title: 'Remove the agents block'
type: 'feature'
created: '2026-12-29'
status: 'ready-for-dev'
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
