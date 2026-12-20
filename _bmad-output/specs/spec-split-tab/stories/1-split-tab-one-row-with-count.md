---
title: 'A split tab is one row with a count'
type: 'feature'
created: '2026-12-19'
status: 'in-progress'
baseline_commit: '58b4027b9c0a4f166f266b3f51bf2d80784a39f7'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-split-tab/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** A window with several work panes is one tab to the sidebar, but it counts nothing about them, and it shows Claude's state only while the active pane runs `claude` (GitHub issue #94).

**Approach:** The model counts a tab's content panes and records whether Claude runs in any of them; the row shows a count mark where there are two or more; Alt+0 finds a Claude in any content pane. Name, program and fields still follow the active pane.

## Boundaries & Constraints

**Always:**
- `src/model.rs` `tabs()` keeps one Tab per window and the active content pane's fields; it adds `panes` (content panes of the window: not `@sidebar`, `@reader`, `@reader_slot`, `@corner`) and `claude_any` (some content pane's `pane_current_command` is `claude`); `status.rs` reads `claude_any` where it reads `tab.field(17) == "claude"` today (the active pane's command), the other fields (`@claude*` are the window's) unchanged.
- `row.rs`: for `panes >= 2` a count mark of at most two cells (the pane count as a digit with a small glyph, e.g. `▥2`; ten or more shows `▥+`) before the program text, counted in the width rules (the name keeps its 8 characters as for the program). A tab with one content pane: byte for byte today's row (the existing row, status and model tests stay green unchanged).
- `tabrail-jump` (Alt+0, `:12-27`): a window's Claude counts when any of its content panes runs `claude` (the awk picks one pane per window today), still by the window's `@claude` and `@claude_waits`; `tabrail-jump-test` stays green, new cases for a window whose active pane is a shell and whose other pane runs `claude`.
- `tabrail-tmux reap` (:81) is unchanged: a window with any content pane is no leftover; a test shows that closing one of two work panes keeps the tab and closing the last closes it.
- Tests: `cargo test` (synthetic list-panes lines: one pane, two, the second Claude, a slot and a corner never counted, the dashboard) and `test/tabrail-split-test` on a throwaway server: `split-window` a work pane, the tab is still one row (`capture-pane` of the sidebar), the mark shows `2`, a Claude stub (a script named `claude` in a temp PATH) in the inactive pane makes the row show its state, `kill-pane` the second removes the mark. README and AGENTS.md (the mark, `claude_any`), CHANGELOG line and `Check:` bullet (in a tab run `tmux split-window -h`: the row gets a count mark; `tmux kill-pane` takes it away).

**Never:** a row per pane, a change to what a one-pane tab shows, writing options from the sidebar, a new hook.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| One pane | as today | row byte for byte | N/A |
| Two panes | shell and shell | one row with the mark `2` | N/A |
| Claude inactive | active shell, other pane `claude` | state shown | N/A |
| Slot, corner | extra non-content panes | not counted | N/A |
| Alt+0 | Claude in the inactive pane, waiting | the tab is found | N/A |

</frozen-after-approval>

## Code Map

- `src/model.rs` (FIELDS :9-14, `tabs` :43-67, `Tab`), `src/status.rs` (:22 `tab.field(17) == "claude"`), `src/row.rs`, their `tests.rs`; `tabrail-jump` (:13-27), `test/tabrail-jump-test`; `tabrail-tmux` `reap` :81; `README.md`, `AGENTS.md`, `CHANGELOG.md`.

## Tasks & Acceptance

**Execution:**
- [ ] `src/model.rs`, `src/status.rs`, `src/row.rs` (+ tests) -- count, claude_any, the mark
- [ ] `tabrail-jump` (+ test) -- any content pane
- [ ] `test/tabrail-split-test`; README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a window with two work panes, when the sidebar draws, then one row carries the count and Claude's state follows the pane that runs `claude`, whichever is active.
- Given every existing test, then no FAIL and a one-pane row is unchanged.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-split-test`, `tabrail-jump-test`, `tabrail-reader-test`, `tabrail-tab-drag-test`, then every `test/*-test`, one at a time; `tabrail-perf-test 5 75` -- expected: no FAIL.
