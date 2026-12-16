---
title: 'The CI panel from a configured command'
type: 'feature'
created: '2026-12-16'
status: 'draft'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Running CI is looked up run by run in other places; no page lists what is running and what just failed (SPEC CAP-3).

**Approach:** The CI pane runs a mode of the `tabrail` binary that, while the page is shown, runs a configured command (global option `@tabrail_ci`) every 30 s and lists its runs: a running mark, name, branch or PR, stage where the source has one, elapsed time counted each second from the run's start, the result of a finished run for 15 minutes. A command that hangs (timeout) or fails marks its own rows `stale` with their age.

## Boundaries & Constraints

**Always:**
- Std-only Rust has no TLS: the command does the fetching (`gh`, `curl`, a script); credentials stay in its own tool, never in a tabrail file, the repo, the journal or on screen.
- A slow or failing command never blanks or stalls the page or another panel; hidden page: nothing runs.
- Tests use a fake command (`test/tabrail-dash-ci-fake`); no test or build contacts a real CI, `gh` or a company service (CLAUDE.md), none runs on the default socket.
- Files under 100 lines; `@tabrail_ci` into AGENTS.md's option list; README.

**Never:** retry, cancel or open a run; history or graphs; storing a token.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Rows | fake prints 3 running, 1 failed | 4 rows, elapsed counting each second | N/A |
| Finish | a run turns done | its result within one refresh | N/A |
| Hang | fake sleeps past the timeout | rows stay, `stale 2m` | other panels keep updating |
| Fail | fake exits non-zero | as a hang | N/A |
| No option | `@tabrail_ci` unset | one line saying so | N/A |
| Hidden | page not shown | no command runs | N/A |

</frozen-after-approval>

## Open Questions

- Which CI is the real source -- options: GitHub Actions only (15 local repos hold workflows, github.com/4teamwork, self-hosted runners) / Jenkins (no `Jenkinsfile` in any checkout) / GitLab / several; and which runs are mine: all, my PRs and branches, or the repos of groups.conf (SPEC question 1). Decides the command, its output and the "mine" filter.
- The tmux server's environment -- options: carries the `withproxy` proxy env / the command sets it (github.com is CONNECT 403 through fabaproxylnz, reachable only through privoxy 127.0.0.1:8118); and where each token lives (SPEC question 2).

## Code Map

- `src/main.rs`, `src/shown.rs`, `src/draw.rs` -- mode switch, shown/hidden, changed-lines drawing; story 2's agents mode is the pattern.
- `test/tabrail-chat-fake` -- how a test fakes `claude`; the model for the fake CI.
- `test/tabrail-test-lib`, `tabrail-dash` (story 1).

## Tasks & Acceptance

**Execution:**
- [ ] answer the open questions, then fix the command's line format (proposal: tab-separated run id, name, ref, stage, start epoch, state, url) in a companion.
- [ ] new `src/ci*.rs` -- run the command with a timeout, parse, rows, stale, elapsed.
- [ ] `test/tabrail-dash-ci-fake`, `test/tabrail-dash-ci-test` -- the matrix rows.
- [ ] `README.md`, `AGENTS.md`.

**Acceptance Criteria:**
- Given the fake printing 3 running and 1 failed run, then 4 rows show and the elapsed times count each second; one run done shows its result within one refresh.
- Given a hanging or failing fake, then its rows read `stale` with an age and the agents and system panels keep updating.
- Given the page hidden, then no CI command process exists.

## Verification

**Commands:**
- `./test/tabrail-dash-ci-test`, `tabrail-dash-agents-test`, one at a time -- expected: no FAIL.
