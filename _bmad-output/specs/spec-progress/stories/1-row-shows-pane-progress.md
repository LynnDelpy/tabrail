---
title: 'A tab's row shows what its pane reports'
type: 'feature'
created: '2026-12-19'
status: 'in-progress'
baseline_commit: '1990ee19f5e496f65fe3d615665addeb841a34b6'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-progress/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** A download, update or build runs in one of 75 tabs and its row says nothing about how far it is (GitHub issue #95).

**Approach:** `tabrail-progress` sets a pane option, the sidebar's model reads it with the tab's other fields and the row draws a one-cell glyph and, with room, the percent at its right edge.

## Boundaries & Constraints

**Always:**
- `tabrail-progress STATE [PERCENT]`: STATE is OSC 9;4's number (0 clear, 1 normal, 2 error, 3 indeterminate, 4 paused), PERCENT 0 to 100 (kept from the last call when a state 1, 2 or 4 comes without one), for `$TMUX_PANE` or `--pane %N`; it sets the pane option `@progress` to `STATE;PERCENT;EPOCH` (`set -p -t`), state 0 unsets it. `tabrail-progress run -- CMD...`: state 3 while CMD runs, cleared at its exit with CMD's exit status unchanged (state 2 for 10 seconds when it failed), cleared on INT and TERM too. Bash, no `eval`, arguments validated (a state outside 0 to 4, a percent that is no number: usage on stderr, exit 2, nothing set), under 100 lines.
- `src/model.rs` FIELDS gets `@progress` at the end (the indexes are read by number); `Tab` carries the parsed value (state, percent, age); `src/row.rs` / `src/status.rs` draw it, display only: one cell at the right edge, `▁▂▃▄▅▆▇█` for the percent (eight steps), `✗` red for 2, `◌` for 3, `⏸` for 4, then ` 42%` only where the name keeps 8 characters (as the program text's rule in row.rs); a Claude tab keeps its Claude state and the glyph stands in front of it. A row with no progress is byte for byte what it is today.
- Cleared as if unset when: state 0; the tab's pane `pane_current_command` is a shell (`sh bash zsh fish dash`) and `@progress` is older than 3 seconds (the program ended); `@progress` is older than 5 minutes (a program that died without clearing).
- Rows redraw within the sidebar's own refresh: no hook, no new tick, nothing on a tab switch (the option is read with the `list-panes` reply that already exists). Perf: `tabrail-perf-test 5 75` no worse.
- Tests: `cargo test` (the row and status tests: each state, the percent steps, the narrow width, a Claude tab, clearing by state 0, by the shell rule and by age) and `test/tabrail-progress-test` on a throwaway server (the helper's validation, the option's value, `run` with a failing command keeping its exit status, a row shown by `capture-pane` of the sidebar and cleared); one tmux test at a time. README (the helper, the option, the glyphs), AGENTS.md (`@progress`), CHANGELOG line and `Check:` bullet (`tabrail-progress run -- sleep 5` in a tab: `◌` on its row, then gone).

**Never:** reading pane output, a wide bar, writing options from the sidebar, a change to a row without progress, a new hook.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Percent | `tabrail-progress 1 42` | glyph `▄`, ` 42%` where there is room | N/A |
| Error | `tabrail-progress 2` | red `✗`, last percent kept | N/A |
| Cleared | state 0, shell again, 5 minutes | row as before | N/A |
| Bad call | `tabrail-progress 9` | usage, exit 2, nothing set | N/A |
| Wrapped | `run -- false` | `✗` 10 s, exit status 1 | N/A |

</frozen-after-approval>

## Code Map

- `src/model.rs` (FIELDS :9-14, `Tab`, `list` :16), `src/row.rs` (the row, 31 lines), `src/status.rs` (what shows right of the name; `status::status(tab, now)`), their `tests.rs`; `test/tabrail-todo-test`, `tabrail-reader-test` (patterns for helper tests); `README.md`, `AGENTS.md`, `CHANGELOG.md`.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-progress` -- the helper
- [ ] `src/model.rs`, `src/row.rs`, `src/status.rs` (+ tests) -- read and draw
- [ ] `test/tabrail-progress-test` -- the helper and the sidebar's rows
- [ ] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a work pane, when `tabrail-progress 1 42` runs, then its tab's row ends in the glyph and the percent within the next refresh, and `tabrail-progress 0` or the end of `run` restores the row.
- Given the change, when `cargo test`, every `test/*-test` and `tabrail-perf-test 5 75` run, then no FAIL and no slower switch.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-progress-test`, `tabrail-reader-test`, `tabrail-tab-drag-test`, then every `test/*-test`, one at a time; `tabrail-perf-test 5 75` -- expected: no FAIL.
