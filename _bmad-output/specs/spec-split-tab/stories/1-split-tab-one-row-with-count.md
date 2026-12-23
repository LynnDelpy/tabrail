---
title: 'A split tab is one row with a count'
type: 'feature'
created: '2026-12-19'
status: 'done'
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
- [x] `src/model.rs`, `src/status.rs`, `src/row.rs` (+ tests) -- count, claude_any, the mark
- [x] `tabrail-jump` (+ test) -- any content pane
- [x] `test/tabrail-split-test`; README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a window with two work panes, when the sidebar draws, then one row carries the count and Claude's state follows the pane that runs `claude`, whichever is active.
- Given every existing test, then no FAIL and a one-pane row is unchanged.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-split-test`, `tabrail-jump-test`, `tabrail-reader-test`, `tabrail-tab-drag-test`, then every `test/*-test`, one at a time; `tabrail-perf-test 5 75` -- expected: no FAIL.

## Implementation Notes

- **The change:** `src/model.rs` (99 lines) keeps one Tab per window and adds `panes` (content panes, counted in a map of its own: the Tab is replaced when the active pane's line comes after another's), `claude_any` and `claude_pane`; `src/status.rs` reads `claude_any` where it read the active pane's command, `src/agents/rows.rs` likewise; `src/row.rs` draws ` ▥N` (` ▥+` from ten) dimmed after the name and before the program, in the width rules after the progress glyph and percent; `tabrail-jump`'s awk marks a window when any content pane runs `claude`. `tabrail-tmux reap` is untouched. Tests: `src/model/tests.rs`, `src/row/tests/count.rs`, `src/status/tests/split.rs`, `src/agents/rows/tests/split.rs`, `src/draw/pin/tests/panels.rs`, `src/record/tests.rs`, `test/tabrail-split-test` (13 checks, new), `test/tabrail-jump-test` (two checks changed or added). README, AGENTS.md, CHANGELOG.
- **Where the frozen text contradicts itself or is silent, and what was built:** (1) "`tabrail-jump-test` stays green" against the matrix row "Alt+0, Claude in the inactive pane: the tab is found": the jump test's check G ("claude in G's first pane, a shell active: not counted") asserts the old rule, so its expectation is turned round (`G B A J`) and a second case added (a shell first and active, claude second: `M B A J`); nothing else of that test changed. (2) "a script named `claude` in a temp PATH" reads `bash` to tmux (AGENTS.md): the stand-in is `exec -a claude sleep 1d`, as in the jump test. (3) The agents panel listed a tab by the active pane's command (`agents/rows.rs`): left alone it would list in Alt+0's order a tab that Alt+0 does not find: it reads `claude_any` too. (4) The session record (`record.rs`) is read by the active pane's id: with Claude in the inactive pane the stale-state correction (Esc while it streamed: `◇`) would never apply. `Tab::record_pane()` is the pane that runs claude if it is the only one, none for two (the window's `@claude*` are one of theirs, a record would be judged against the other's), the active pane with no claude; `record::attach` is the one lookup for frame.rs and agents.rs, tested. (5) `Progress` and its parser moved from `model.rs` to `progress.rs` (a pure move) to keep `model.rs` under 100 lines. (6) The dashboard's panels count as panes (`panes` is 3 or more there), its pinned row draws no mark (a test): the matrix says the dashboard is not a split tab. (7) At a width where the 3-cell count does not fit but the 2-cell program does (pad 9 with a Claude status), the program shows and the count does not, so the row is the one-pane tab's: pinned in `count.rs`, said in the README.
- **The progress hand-over, as the peer asked:** the SPEC's row rule stands (name, program and fields are the active pane's), so a progress report from a pane that is not active does not show on the one row until that pane is active; nothing in the SPEC made it have to. The glyph and the percent keep their room over the count (the sweep in `count.rs`: over every width 8 to 26, lead of 0 to 5 guide columns and pad 0 to 4, the glyph and percent show exactly where the one-pane row has them, the row as wide as it was).
- **Limits, documented, not fixed:** Claude's state comes before the active pane's own `⏱`, `✗` and `✓` (the contract's literal substitution: `status()` returns early); Alt+0 and the agents panel's Enter select the window, not the Claude pane, so a waiting Claude's answer typed after Alt+0 goes to the active pane; the agents panel's topic is the active pane's name; with two Claudes the window's `@claude*` are the last writer's, and one `SessionEnd` clears them for both (the hook is vmConfig's, the next story); while the sidebar itself holds the keyboard no work pane is active, and `tabs()` has always kept the first one's line, so a split tab's name, program and progress jump to pane 0 then; a new tab's sidebar, slot and corner are marked by a later call than the one that makes them, so a tick of `▥2` can show (no hook is added, as the story says: the next redraw is within a second); restored panes are unmarked until their programs set their options.
- **Verification:** `cargo test` 406 + 7; `test/tabrail-split-test` 13 ok (on the release tip 6 fail: the count, the state of a Claude in the inactive pane, Alt+0 and the closed-pane cases); the 47 `test/*-test` one at a time, every one rc 0 with no FAIL, none empty, her groups file's hash `d42e44bd9c47` unchanged around each; 18 Rust mutants (the count rule, the width order, `claude_any`, `record_pane`, `record::attach`, the agents filter, the status order) and 3 awk mutants of `tabrail-jump`, all killed; `tabrail-perf-test 5 75` alternated twice (head, base, base, head and base, head, head, base): the 75-tab switch 28, 27, 27, 28 ms head against 29, 27, 28, 28 ms base, idle 0.63 to 0.67% on both, `rc=0`, groups hash unchanged.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the session record is read by the active pane's id: Claude in the inactive pane never gets its stale-state correction (gap: high) | high | patch | `record_pane()` and `record::attach`, a unit test on the lookup (an inactive pane, either line order, one pane, two Claudes, no Claude) |
| two Claudes in a window: one's record judged against the other's `@claude_at` turns `● waits` into `◇` (edge: medium) | medium | patch | no record for two; the state is the window's, the last writer's |
| the old jump check G asserts the opposite of the matrix; the jump test would stay green without the awk change; shell first and claude second untested (gap: medium) | medium | patch | G turned round, a case for the shell-first layout, killed by moving the `cl` rule below the skip line (`jump-test` and `split-test` both fail it) |
| README still said the state shows only for the active pane (blind, gap, edge: medium) | medium | patch | two paragraphs edited (the hook paragraph and Alt+0's) |
| the shown tab was never split; the reader bar's place never compared (blind, gap: medium) | medium | patch | a check on the shown tab: `❯ solo ▥2`, `at` and the sidebar size as before |
| only `after-kill-pane` of reap tested; a natural exit untested (gap: low-medium) | low | patch | one of two and the last pane closed by `exit` as well as by `kill-pane` |
| the "mark goes" checks passed without the feature; check 1 could pass with no reader or slot; timing reads, an empty pane target, bytes against columns, the 26 hard-coded (gap, blind: low) | low | patch | the mark asserted before it is taken away, `marked`, polling for the row and for Alt+0, a guard on the pane, `LC_ALL=C.UTF-8`, the width read from the sidebar |
| a pane named `claude-code` or a substring awk match would count (gap: low) | low | patch | a waiting tab with such a pane is never visited; the awk mutant `~ /claude/` fails the test |
| the count could take the glyph's room and the widths stay equal (gap: low); the sweep stopped at lead 5 and pad 4 only in samples (edge: low) | low | patch | the sweep over every lead 0 to 5 and pad 0 to 4, the glyph and the percent present exactly where the one-pane row has them |
| an inactive pane's progress is never shown (gap: low) | low | patch | a model test both ways |
| two Claudes show one state (gap: low) | low | patch | a status test |
| an idle or done Claude in an inactive pane hides the active shell's timer and failure (edge: medium) | medium | document | the contract's literal rule; kept, said in the README and AGENTS.md; whether `idle` should give way is the peer's |
| Alt+0 selects the window only: the keyboard stays in the shell, not Claude's pane (blind: low-medium) | low | document | one `select-window` is the helper's contract; a `select-pane` is a new behaviour, offered to the peer |
| the agents panel's topic is the active pane's name (blind: low) | low | document | limits above |
| a new tab or a restore counts its unmarked sidebar, slot or corner for a tick (edge: medium, cosmetic) | medium | document | no `refresh` added to `ensure` (the story: no new hook, `ensure` stays): limits above |
| the sidebar holding the keyboard keeps the first pane's line (edge: low) | low | document | older than this story; limits above |
| `fn count` shadowed by its own result; a stale doc on a test helper; `… ✎ 2m` is no state text; story names in public docs (blind: low) | low | patch | `panes_mark`, the doc, `✎ 2m`, "not yet" |
| `model.rs`'s `Progress` moved out, imports merged in a test file (blind, edge: low) | low | accept | needed to stay under 100 lines; the merge keeps `agents/rows/tests.rs` at 100 |

