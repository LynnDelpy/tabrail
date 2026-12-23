---
title: 'The open CI run names its keys'
type: 'feature'
created: '2026-12-23'
status: 'in-review'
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

**Approach:** `src/ci/open/legend.rs` (new, `screen.rs` is 87 lines): `legend(&Open, width) -> Option<String>`, drawn by `screen()` as one dim row above the URL row. Keys, joined by two blanks, only those that act: `l log` (`l stages` in the log view), `c stop` while the run runs or waits, `r restart` when it is over, `← back` always; with no `@tabrail_ci_ctl` only `← back`; a run gone from the list only the keys that still act (read `keys.rs`). The legend row gives way first when the panel is too short for the run's line, one body row and the URL row.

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
- [ ] `legend.rs` and its tests, the `screen()` change, the open-run tests updated, README, CHANGELOG with the `Check:` bullet (open a run in the CI panel: the legend reads `l log  c stop  ← back` for a running one).

**Acceptance Criteria:**
- Given each row of the matrix, then the legend text, and it is one row above the URL row, dim.
- Given a panel of 4 rows, then no legend and the rows as before.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-dash-ci-open-test`, `test/tabrail-dash-ci-test`, `test/tabrail-dash-grow-test` (the CI panel grown) -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
