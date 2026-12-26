---
title: 'State classes and their marks'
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

**Problem:** a chat's state shows as the text of its tab's row (`✎ 1m`, `● waits`, `✓ 4m`); nothing gives it one class and one mark that the agents panel and a block can share (SPEC CAP-1).

**Approach:** `src/look/class.rs` (new, a sibling module): a pure function from a `Tab` (after `status::status` and the record's correction) to `Class::{NeedsYou, Working, Done, Idle, Failed}`: needs you is `waiting` or a blocked push or merge (`@gate_wait`, from the gate's story 5 if present: an absent option is none); working the busy states; done a `done` not yet looked at (`@finished`); idle `idle` and `◇`; failed `✗`. `mark(class, shapes)` gives a coloured dot by default (`●` in the class's colour) and, with the setting `Status marks: shapes`, a glyph of its own per class (proposal: `◆` needs you, `▶` working, `✓` done, `○` idle, `✗` failed). The agents panel (`src/agents/rows.rs`) draws the mark in front of the agent's row. A settings row `Status marks` (dots or shapes) is added to the page of spec-chat-gate's story 1.

## Boundaries & Constraints

**Always:**
- The state machine is untouched: only the result of `status.rs` and `record.rs` is read; tests for every state `status.rs` knows, a table in the test.
- The five marks differ in glyph under `shapes` (a test) and in colour under `dots`; no colour alone distinguishes shapes.
- A tab with no Claude has no class; the agents panel's rows, order and notes are otherwise as before (its pinned tests).
- Files under 100 lines; unit tests beside the module; README (the marks), AGENTS.md (the setting), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a new tmux call; touching the hook or `@claude*`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Waiting | `@claude waiting` | NeedsYou | N/A |
| Blocked push | `@gate_wait` `2;REPO`, state idle | NeedsYou | N/A |
| Working | `writing`, `running`, `thinking` | Working | N/A |
| Done unseen | `done` and `@finished` | Done | N/A |
| Done seen | `done`, not marked | Idle | N/A |
| Idle | `idle`, `◇` | Idle | N/A |
| Failed | `failed` | Failed | N/A |
| No Claude | a shell tab | no class | N/A |
| Shapes | the setting on | five distinct glyphs | N/A |
| Stale | a crashed Claude's leftover `@claude` | none (status.rs's rule `claude_any`) | N/A |

</frozen-after-approval>

## Code Map

- `src/status.rs`, `src/record.rs`, `src/agents/rows.rs` and `src/agents.rs`, `src/draw.rs` (`fg`), story 1 of spec-chat-gate (`src/settings`).
- Tests: `src/look/class/tests.rs`, `src/agents/rows/tests.rs`.

## Tasks & Acceptance

**Execution:**
- [ ] The class function, the marks, the panel's use, the settings row, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the class and the mark.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-dash-test`, `test/tabrail-settings-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
