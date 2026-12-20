---
title: 'A tab's row shows what its pane reports'
type: 'feature'
created: '2026-12-19'
status: 'done'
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
- [x] `tabrail-progress` -- the helper
- [x] `src/model.rs`, `src/row.rs`, `src/status.rs` (+ tests) -- read and draw
- [x] `test/tabrail-progress-test` -- the helper and the sidebar's rows
- [x] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a work pane, when `tabrail-progress 1 42` runs, then its tab's row ends in the glyph and the percent within the next refresh, and `tabrail-progress 0` or the end of `run` restores the row.
- Given the change, when `cargo test`, every `test/*-test` and `tabrail-perf-test 5 75` run, then no FAIL and no slower switch.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-progress-test`, `tabrail-reader-test`, `tabrail-tab-drag-test`, then every `test/*-test`, one at a time; `tabrail-perf-test 5 75` -- expected: no FAIL.

## Implementation Notes

- **The change:** `tabrail-progress` (62 lines: `STATE [PERCENT]`, `--pane %N`, `run -- CMD...`), `src/model.rs` (`@progress` at the end of `FIELDS`, index 27; `Progress` parsed strictly into `Tab.progress`: a state outside 1 to 4, a percent over 100, a sign, a fourth word, anything but digits is no progress), `src/progress.rs` (41 lines: `mark`, the glyph, percent and colour of a report at `now`, and when it is hidden), `src/row.rs` (the glyph and percent composed there, not in `status::status`, which the agents panel calls too; a tab with no progress adds not a byte). Tests: `src/progress/tests.rs`, `src/row/tests/progress.rs` and `layout.rs`, the rows pinned first on the unchanged code (`rows_without_progress_byte_for_byte_as_before`: a Claude tab, a timer tab, a bare tab), `test/tabrail-progress-test` (23 checks on a throwaway server with the real sidebar). README, AGENTS.md, CHANGELOG.
- **Where the frozen text is silent or contradicts itself, and what was built:** (1) The shell rule (a shell in the foreground for over 3 s hides the report) ends `run -- CMD` at 3 s: tmux's `pane_current_command` is the name of the process leading the foreground group, and the wrapper is a bash script, a shell to the sidebar (the same finding as restore story 3). `run` re-execs itself with `exec -a` under CMD's own name (`tabrail-progress` for a shell's name, a name with a leading dash, `rbash`: bash changes behaviour by its name), and stamps the report anew every minute (`TABRAIL_PROGRESS_BEAT`, 1 to 299), or the 5-minute rule would end a long build. (2) A failed `run` shows `✗` for 10 seconds, but the shell rule is 3: the rule is 10 seconds for state 2. (3) The sidebar only hides a report, nothing unsets it (it writes no option), so a hidden `✗` came back when `vim` started within 5 minutes: a failed `run` unsets its own error after 10 s (compare and clear). A report that a script left behind and never cleared still shows again when a non-shell starts in the pane within the 5 minutes: documented. (4) Several readings of the layout: glyph in front of the status, always one cell and dropped where the marker, the status and it do not fit (a narrow row is never wider than it was); the percent before the program text, both only where the name keeps 8 characters; an error shows its percent only where one was known; an indeterminate state has none. (5) `STATE` outside tmux (no `$TMUX`) does nothing and exits 0, where the story says `$TMUX_PANE` is implied: a script that reports must not die where there is no tmux, as `run` does not; a bad call is still exit 2, a pane that is gone exit 1. `$TMUX_PANE` without `$TMUX` is taken for none (it would be the default server's pane of that number). (6) A stamp over 60 s ahead (milliseconds typed by hand, a clock far off) is no report; one under that is new. (7) `run` inside a `run` of the same pane is the command alone; exit 130 and 143 (stopped by INT or TERM) clear it, a failure shows `✗`. (8) `dash` is in `progress.rs`'s own shell list, not in `name::shell`, whose list makes the program mark of a tab without progress.
- **Tried and left out:** `\e[?7l` in the sidebar so that a row measured too short (wide characters: emoji, CJK) is cut and not spilled onto the next screen row: every row ends with `\e[K`, which with wrapping off erases the last column of a full row, and the glyph was the first to go (the test showed it). The measure stays `chars().count()`.
- **Limits, documented:** the row follows the tab's active content pane (a report from another pane of a split tab shows while it has the focus; spec-split-tab decides); the option is the pane's, but set on a window or globally it shows on every pane and `tabrail-progress 0` does not unset it there; a TERM on the wrapper alone leaves CMD running (a group-wide one reaches both), two wrappers at once in one pane share the option; CMD is a program, not a shell function; Ctrl+Z in a program that stops only its own process hangs under any wrapper; `⏸` is one cell to tmux 3.8 (the cursor after it), a terminal may draw it wider as it may `⏱`; a folded group shows no tab row.
- **Verification:** `cargo test` 387 + 7 (15 new: `progress`, `row`, the pinned rows); `test/tabrail-progress-test` 23 ok; 20 negative controls on the Rust side and 16 on the helper in scratch worktrees, each failing the check that guards it (a dead clamp, an equivalent mutant, was removed); a row without progress is byte for byte the release tip\'s (the pinned rows, written first on the unchanged code, and a differential dump of 100,800 rows against 1990ee1 by the gap reviewer); the 46 `test/*-test` one at a time with her groups file\'s hash `d42e44bd9c47` unchanged around each, every one rc 0, none empty; `tabrail-perf-test 5 75` alternated head, base, base, head and base, head, head, base against a build of 1990ee1: the 75-tab switch 28, 30, 27, 28 ms against 27, 27, 28, 28, idle 0.65 to 0.72% against 0.63 to 0.65%, `ctl=1` (the 30 ms ran at a load of 3.5).

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a report hidden by a shell comes back when a non-shell starts in the pane; a failed `run`'s `✗` revived for 5 minutes (blind, edge, gap: high) | high | patch | a failed `run` unsets its error after 10 s; the rest documented (the sidebar writes no option); `✗` checked after a program started |
| the shell rule ends `run -- CMD` at 3 s, and a long build at 5 minutes (advisor, own measurement: high) | high | patch | `exec -a` under CMD's name and a heartbeat; the tmux test checks `pane_current_command`, ◌ at 6 s of 10, the heartbeat's rescue of an aged report |
| the glyph is always drawn: a row dragged narrow gets wider than it was (blind, edge: low) | low | patch | the glyph is dropped where it does not fit; a sweep over leads with columns |
| a stamp far ahead never expires (blind, edge: medium) | medium | patch | over 60 s ahead is none; both a minute and milliseconds tested |
| Ctrl+C on a command that handles it and exits 130 left a `✗`; README said it clears (blind, gap: medium) | medium | patch | 130 and 143 clear; a trapping command in the tmux test |
| a nested `run` cleared the outer one (blind, edge: medium) | medium | patch | the inner is the command alone (`TABRAIL_PROGRESS_ACTIVE`) |
| `STATE` outside tmux exits 2, `TMUX_PANE` without `TMUX` writes to the default server (blind, edge: medium) | medium | patch | no `$TMUX`: nothing, exit 0; checked with `TMUX_PANE` set |
| an interval of 0 is a hot loop (blind, edge, gap: medium) | medium | patch | 1 to 299, else 60; the test counts the calls of a stand-in `tmux` |
| `✗ 0%` for a percent never known (blind, edge: low) | low | patch | `run` starts at 0 and an error shows its percent only above 0 |
| `rbash` and a leading dash as CMD change how the wrapper acts (edge: low) | low | patch | the guard list is longer and names with a dash lead as `tabrail-progress` |
| the bad-call check could not fail, "before it asks any server" was unobservable; valid boundaries never ran (blind, gap: high) | high | patch | a stand-in `tmux` that logs calls: none after 14 bad calls; `1 100`, `1 0`, `1 08`, `1 007`, `4` after `1 50`, `1 ''` |
| layout boundaries had survivors (`<=` for `<`, the status left out of the percent test, a bar glyph) (gap: medium) | medium | patch | pad 10 and 11, a Claude tab at 25 and 27 cells, steps 63 and 74, each killed by a mutant |
| only the current tab's row was ever read; timing with 0.5 s slack; absence checks on an empty row (gap: medium) | medium | patch | another tab's row, polling with a deadline, a non-empty row required |
| the sidebar's autowrap and wide characters spill the row (edge: medium) | medium | document | `?7l` tried and reverted (limits above) |
| a report from an inactive pane, a window-level option, a TERM to the wrapper alone, parallel wrappers, a shell function as CMD (blind, edge: low) | low | document | limits above, in the README |
