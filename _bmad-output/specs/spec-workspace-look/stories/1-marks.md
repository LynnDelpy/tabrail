---
title: 'State classes and their marks'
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
- [x] The class function, the marks, the panel's use, the settings row, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the class and the mark.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-dash-test`, `test/tabrail-settings-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `src/look.rs` (the module, `KEY` and `shapes(file)`), `src/look/class.rs` (`Class`, `of(tab, now)`, `mark(class, shapes)`, `unseen`; 56 lines), `src/look/class/tests.rs` and `tests/marks.rs`; `src/agents/rows.rs` (`Entry.class`, the mark in `line`, `shapes` in `line` and `screen`), `src/agents.rs` (reads the settings file on each draw), `src/settings/rows.rs` (`Kind::Choice`, the row `Status marks`), `src/draw.rs` (the palette key `failed`: its doc line and two arms of `hex`, and `pick`, the lookup `hex` makes, taken out so a test can give it a palette), `src/main.rs` (`mod look;`, the two `use` lines made one: the file stays at 100 lines). Tests: `test/tabrail-dash-agents-test-marks` (new), `-agents-test` (the `same` helper skips the mark), `test/tabrail-settings-test` (the sixth row), the pinned row texts of `src/agents/rows/tests*.rs` (two columns more, nothing else).

Readings, taken to the spec chat before building and accepted (2026-12-28):
- **Done needs `@finished`, which nothing sets for a Claude chat** (frozen matrix: `done` and `@finished` is Done, `done` unmarked is Idle). tabrail.tmux's `pane-command-finished` sets it for a shell command of 10 s or more out of sight, `after-select-window` clears it, and `tmux-claude-state` on Stop does `state done; took` and leaves it alone. So built as written a finished chat reads idle in its mark until something writes `@finished`: the spec chat first ruled a one-line hook change (a), then withdrew it (the SPEC's constraint and the story's Never forbid touching the hook; only Lynn renegotiates it) and gave the writer to story 4's hub. `unseen(tab)` is the one place, one line. No departure from the frozen text; a known gap, in README, the Check bullet and the PR.
- **Class from `@claude` and the record's correction, never `own()`** (advisor): a Claude tab with an empty `@claude` is Idle, so a failed command, a long one or the `✓` of the shell next to a chat is not the chat's class (`status::status` would return its `own()` for such a tab: pinned with a split tab). A refused push or merge (`@gate_wait`, a `Seat` runs Claude) is NeedsYou whatever the state is, a failed or working chat included (the spec's order puts needs you first); the panel's tier order is unchanged.
- **A fifth colour**: `fail` is an alias of `wait` in `draw::hex` (the same red), so under `dots` NeedsYou and Failed would not differ. One palette key, `failed` (Mocha peach `fab387`, `TABRAIL_PALETTE` may set it), is used by the mark only; `hex("fail")` is still `f38ba8` (pinned), the `✗` text keeps its colour. Story 3's themes have to name the key.
- **The agents panel always draws the mark** (a dot by default) after the `❯ ` cell and one blank: two more columns per row, the topic's room is `width - (state + group + 8)` where it was `+ 6`; every pinned row text of the panel changes by exactly that and nothing else. Under the default a waiting row reads `● ● waits` and under `shapes` a done row `✓ ✓ 2m`, because the state text starts with its own glyph: left byte for byte, the spec chat took the question for story 2.
- **`Status marks`** is the sixth row (appended: the tests index the others), `Kind::Choice(&["dots", "shapes"])`, the first the default, a value the list lacks reads as the default, and it needs nothing on the machine. The key `marks` is read by `look::shapes` (the page's `value` and the look agree: pinned over eight spellings), no bash reader knows it. The panel reads the file on each draw (about twice a second, a file read, no tmux call).
- The sidebar's frame path is untouched (no `Row`, no `draw::` change but one match arm of `hex`): nothing to pin byte for byte there; the panel's lines are pinned by the updated tests. The spec chat runs the perf ABBA.
- Baseline for every review and mutant diff: `3f2ccf7e80b78b167e732029345a044a4069d90f` (the release branch with the merge of release 12-27 in; the story's `baseline_commit` 67edfa7 is older and would include the menu and gate stories).
