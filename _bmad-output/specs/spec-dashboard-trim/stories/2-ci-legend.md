---
title: 'The open CI run names its keys'
type: 'feature'
created: '2026-12-23'
status: 'done'
baseline_commit: '1c386d2'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/trim-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Enter opens a run with its stages, `l` shows the log, `r` restarts and `c` stops (README, `src/ci/open*`), but nothing on screen names these keys: Lynn does not know they are there (SPEC CAP-2).

**Approach:** `src/ci/open/legend.rs` (new, `screen.rs` is 87 lines): `legend(&Open, width) -> Option<String>`, drawn by `screen()` as one dim row above the URL row. Keys, joined by two blanks, only those that act: `l log` (`l stages` in the log view), `c stop` while the run runs or waits, `r restart` when it is over, `← back` always; with no `@tabrail_ci_ctl` only `← back`; a run gone from the list only the keys that still act (read `keys.rs`). The legend row gives way first: a panel of four rows or fewer has the run's line, its body and the URL row only (the matrix and the criteria decide, five rows give the legend).

## Boundaries & Constraints

**Always:**
- Files under 100 lines; unit tests beside the module (`legend/tests.rs`); the existing open-run checks assert rows by position: update them, never weaken them (`tabrail-dash-ci-open-test`, `src/ci/open/tests.rs`).
- A grown panel's Esc is the page's, `←` goes back: the legend says `←`, never `Esc`.
- The list view, the keys and what a key does do not change. The `stop NAME? y/n` question and `msg` keep the URL row as now.
- Synthetic names only; README (the CI panel's open-run paragraph) and CHANGELOG with a `Check:` bullet.

**Never:** a new key; a read of Jenkins or any service from a test (the CI fake only); a `tabrail-tmux restart` against her server.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Running | state running or queued, command set | `l log  c stop  ← back` | N/A |
| Over | passed, failed or cancelled, command set | `l log  r restart  ← back` | N/A |
| Log view | `l` pressed | `l stages` instead of `l log`, the rest as the state says | N/A |
| No command | no `@tabrail_ci_ctl` | `← back` | N/A |
| Gone | the run left the list | only the keys that still act | N/A |
| Short | 4 rows or fewer | no legend: run line, body, URL row | N/A |
| Narrow | 20 columns | the row cut at the panel's width, `fit` as every row | N/A |

</frozen-after-approval>

## Code Map

- `src/ci/open/screen.rs` (`screen`, `last`: the row above `last`), `src/ci/open.rs` (`Open`: `run`, `log`, `gone`, `has_cmd()`, `live()`), `src/ci/open/keys.rs` (what each key does), `src/ci/runs.rs` (`State`, `State::live`), tests `src/ci/open/tests.rs`, `test/tabrail-dash-ci-open-test` and the CI fake `test/tabrail-dash-ci-fake`.

## Tasks & Acceptance

**Execution:**
- [x] `legend.rs` and its tests, the `screen()` change, the open-run tests updated, README, CHANGELOG with the `Check:` bullet (open a run in the CI panel: the legend reads `l log  c stop  ← back` for a running one).

**Acceptance Criteria:**
- Given each row of the matrix, then the legend text, and it is one row above the URL row, dim.
- Given a panel of 4 rows, then no legend and the rows as before.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-dash-ci-open-test`, `test/tabrail-dash-ci-test`, `test/tabrail-dash-grow-test` (the CI panel grown) -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

- **The change:** `src/ci/open/legend.rs` (new, 33 lines: `body(height)` and `legend(&Open, width) -> Option<String>`), `src/ci/open/screen.rs` (`screen()` takes the body rows and the legend from `body`, pushes the legend before the URL row; `row` is `pub(super)`), `src/ci/turn.rs` (one call: `open.fit(open::body(size.1).0)`), `src/ci/open.rs` (the module and the re-export), tests `src/ci/open/legend/tests.rs`, `src/ci/open/screen/tests.rs` (the log view's test one row taller, nothing weakened), `src/ci/select/act/plan/tests.rs` (the legend against `plan()`), `test/tabrail-dash-ci-open-test` and `-keys`, README (the open-run paragraph), CHANGELOG (a bullet and a `Check:` under the `2026-12-24` heading), AGENTS.md (one sentence on the legend).
- **One body height:** `body(height)` gives the rows for the stages or the log and whether the legend has its row (from 5 rows), and both `screen()` and `turn.rs` take it from there: the scroll bounds (`Open::fit`, `span`, `most`, which the arrows read) agree with what is drawn, so the last stage can be scrolled to just above the legend (a unit test). A test pins that `turn.rs` makes the call (`include_str!`), since nothing else drives it.
- **Read the spec one way:** (1) the threshold is the matrix's and the acceptance criterion's: 4 rows or fewer have no legend, so it shows from 5, with 2 body rows; the Intent's "too short for the run's line, one body row and the URL row" would say 4. (2) The keys named are the keys that act, as `select/act/plan.rs` runs them: `c stop` when a command is set, the run has a URL the command is given and its state (as the list last gave it, gone or not) is running or queued, `r restart` when it is over; `l log` (`l stages` in the log's view) when a command is set; `← back` always; with no command `← back` alone, as the matrix says. A test loops state, command and URL over `plan()` and the legend. (3) A run that is gone: `keys.rs` has no `gone` logic (the story's "read keys.rs" points at the wrong file); `plan.rs` and `target()` take the run as the list last had it, so the legend keeps the keys of that state (a gone run that was running reads `c stop`). (4) Two blanks in front, as the other body rows and the layout sketch.
- **Limits:** the legend reads the command the panel read when the run was opened, the keys `r` and `c` read it again at each press, so changing `@tabrail_ci_ctl` while a run is open shows the old legend until it is reopened; the legend and the key use the run as the last list refresh gave it (30 s by default), so after a run ends the legend says `c stop` until the list says so; while `stop NAME? y/n` is open or a command runs the legend still names keys that only answer or say `busy`; in a narrow panel the row is cut from the right like every row, so `← back` goes first (23 to 29 columns are needed for the longest forms); `l` is not named with no command though it acts and says how to set it (the matrix), and `l log` is named with a command and no URL though the view then says why it is empty; a grown panel has the page's `◂ back   Esc` bar above and the legend's `← back` (which closes the run), as the contract has it; the "what the list gave" view loses a row at small sizes; `dim` is the theme colour `fg("dim")` (a unit test), not checked in a real pane.
- **Verification:** `cargo test` 502 + 7, no FAIL; `tabrail-dash-ci-open-test` 48 checks (41 before: 7 new, 2 changed in place), `tabrail-dash-ci-test` 32, `tabrail-dash-ci-ctl-test` 15, `tabrail-dash-grow-test` 76, `tabrail-dash-arrows-test` 34, no FAIL, her groups hash `d42e44bd9c47` unchanged around each, one tmux test at a time, throwaway servers with the CI fake only (nothing contacts a CI or GitHub), no file over 100 lines. A scrub of every added line (and the PR text) against the real names read locally and the usual words: none. Not run: the whole suite (nothing outside the open run's screen changed), `tabrail-perf-test`, and mutation runs of my own. The grown panel has 80 stages in the shell test: `j` in batches reaches `s80` directly above the legend, `k` goes back to the top before Alt+o (a first try pressed 40 times, one short of the end, and then counted `✓  s` rows with `build` scrolled out of view: my test's slip, not the panel's; reproduced with diagnostics before it was fixed).

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round, on the diff without `_bmad-output`.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| nothing tied the legend to `plan()`: editing one left the other green (gap: medium) | medium | patch | a test loops state x command x URL over `plan(...).is_ok()` and the legend's `c stop` and `r restart` |
| `turn.rs`'s one call was driven by no test (gap: medium) | medium | patch | a unit test pins the call in the source; the scroll to the last stage above the legend is a unit test through `body` and a shell check in the grown panel (`j` to `s80` just above the legend, `k` back to the top) |
| no real-panel check of no command, a gone run, the grown panel; the question on the last row; a narrow panel (gap: medium) | medium | patch | shell checks for the first three (80 stages in the grown panel: a stage row directly above the legend); unit tests for the last two |
| the `Check:` bullet reran a real pipeline with `r`, needed a running run, left out Alt+o (gap: low) | low | patch | `c` is answered `n`, `l`, Alt+o and `←` are named; both states are described |
| AGENTS.md overclaimed and sat mid-bullet (gap: low) | low | patch | moved to the end of the bullet, says what is tested |
| the threshold: the Intent says 3 rows plus a legend, the matrix and AC say 4 or fewer have none (edge: medium) | medium | document | the matrix and AC are the testable reading; shown from 5 rows |
| a run that is gone: "read keys.rs" (edge, gap: low) | low | document | `keys.rs` has no `gone` logic; `plan.rs` is followed |
| the legend reads the command at open, the keys at each press (blind, edge, gap: low) | low | document | in the limits |
| the legend lags a run that ends while open, and names keys while a question or a command is active (edge, blind: low) | low | document | in the limits; the keys' semantics are unchanged |
| `← back` is cut first in a narrow panel (blind, edge: low) | low | document | the matrix says cut at the panel's width |
| `l` hidden with no command, `l log` named with no URL (blind, edge, gap: low) | low | document | the frozen matrix; the view says why |
| two `back`s in a grown panel; the list-given view loses a row (blind: low) | low | document | the contract |
| dim is proven only as the theme colour (gap: low) | low | document | `fg("dim")` in a unit test; a real-pane colour check would pin a theme value |
| the `runs` that restores the list in the keys test is not a `check` (gap: low) | low | reject | a failed restore shows in the next check |
