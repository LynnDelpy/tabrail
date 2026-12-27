---
title: 'The chat section of the menu'
type: 'feature'
created: '2026-12-26'
status: 'ready-for-dev'
baseline_commit: '6d7158b'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-tabrail-menu/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/push-gate.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the gate's values and the review live in the tab's right-click menu and a key; the menu Lynn opens all day does not show them (SPEC CAP-2).

**Approach:** the Chat section of `tabrail-menu` for the current pane's tab: where a Claude runs (the chat's pane as story 4 of the gate picks it), `Push: VALUE (from pane|project|global)`, `Merge: VALUE (…)`, each cycling blocked, once, allowed, default through `tabrail-gate set` and the `sidebar-refresh` buffer (default is `set KIND unset`: the chat has no value of its own and the project's line or the file's value decides, as the tab's right-click menu has it), and `Review (N)` where `@gate_wait` says N (`Review` for a merge's mark, no count; `tabrail-gate review PANE CLIENT`, which the sidebar's menu runs, and `tabrail-gate review --label PANE` says whether there is an entry). The value and where it came from are asked of `tabrail-gate value` at open. A tab with no Claude, a tab with nothing waiting, the `review` row off in the settings page or no lazygit on PATH (for Review only) and the gate switched off in the settings page grey their entries (`-`), the last one saying why.

## Boundaries & Constraints

**Always:**
- The same values the tab's right-click menu and the hooks read (one resolution, `tabrail-gate`); no second copy of a rule.
- At most three tmux calls to open the menu, with this section included.
- Letters plain and unique (story 1's test).
- Files under 100 lines; `test/tabrail-menu-test-chat` with fake Claude panes and scratch repos as the gate's tests have them; README, AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a second place that writes `@gate_*`; reading a repo.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Claude tab | pane option unset, project line allowed | `Push: allowed (project)` | N/A |
| Cycle | the push letter | blocked then once then allowed then default then blocked, the next hook call sees each (default: no pane option) | N/A |
| Review | `@gate_wait` `2;REPO` | `Review (2)` runs the review | N/A |
| Merge mark | `@gate_wait` `merge;REPO` | `Review` (no count) runs the review | N/A |
| Nothing waits | no option | `Review` greyed | N/A |
| Review off | the settings page's `Review` row off, or no lazygit | `Review` greyed, says why | N/A |
| No Claude | a shell tab | the three entries greyed | N/A |
| Split | two Claudes | the chat `tabrail-gate-pick` finds (`Tab::chat`: the only Claude pane, else the pane `@claude_multi` names, else the first) | N/A |
| Gate off | the settings page says off | greyed, says `gate off` | N/A |

</frozen-after-approval>

## Code Map

- Story 1's `tabrail-menu`, the gate's `tabrail-gate` (`value`, `set`, `review`), `tabrail-gate-pick` (its awk finds the chat: the same rule as `Tab::chat` in `src/model/tab.rs` and `tabrail-jump`; change them together).
- Tests: `test/tabrail-menu-test-chat`.

## Tasks & Acceptance

**Execution:**
- [ ] The section, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (Ctrl+Space on a Claude tab: `Push: blocked (global)`, press its letter, `once`).

**Acceptance Criteria:**
- Given each row, then the menu's entries and the pane option.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-menu-test`, `test/tabrail-menu-test-chat`, `test/tabrail-gate-test`, `cargo test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
