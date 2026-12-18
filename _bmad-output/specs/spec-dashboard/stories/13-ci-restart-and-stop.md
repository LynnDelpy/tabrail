---
title: 'Restart and stop CI runs from the panel'
type: 'feature'
created: '2026-12-18'
status: 'done'
baseline_commit: '018ce4b7fd4f463f74c8b633483a726598fa8497'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/stories/9-connection-control.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/stories/12-ci-click-and-open-in-place.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The CI panel only shows runs; Lynn wants to restart and stop them from the page (SPEC CAP-13).

**Approach:** `r` on a finished run runs `CMD rerun URL`, `c` on a running or queued run asks `stop NAME? y/n` and runs `CMD cancel URL`, with `CMD` the command named by `@tabrail_ci_ctl` (story 12 already uses it for `detail` and `log`); the message shows on the panel's last row. The default command for GitHub runs is a vmConfig script over `gh`.

## Boundaries & Constraints

**Always:**
- The runner, the confirm state and the rules are story 9's (merged before this): arguments, never a shell string; one command at a time (`busy: NAME`); a session of its own with a time limit (rerun 30 s, cancel 15 s) that neither a hidden page nor the panel's exit kills; stdout read capped, its last line is the message, a non-zero exit shows `NAME: failed (code N): <last line>`; `y` runs, Esc, `n` or any other key cancels, a move clears the prompt; the message stays until the next key. Reuse that code (move it to a shared place if both panels need it), do not copy it. `detail` and `log` stay story 12's read-only kill-on-drop jobs.
- `r` only on `passed`, `failed` or `cancelled` runs, `c` only on `running` or `queued`; any other run: a last-row line saying why, nothing runs. Both work in the list and in an open run (story 12): in an open run the same keys act on that run.
- The URL is the run's URL from the source line, validated as in story 12; `NAME` in the prompt is the run's name (repo and branch) as the row shows it, cut to the panel's width.
- `@tabrail_ci_ctl` unset: `no @tabrail_ci_ctl (README)`.
- The list's rows still come from `@tabrail_ci` only: after a command the next refresh shows the state; the panel asks for an early refresh once the command has ended (the CI source's `next` set to now), not more often than the interval allows twice.
- **vmConfig** (`~/Dev/vmConfig/tabrail-ci/ctl`, its own `lde/tabrail-ci-ctl` branch, commit, push, `gh pr create`, `gh pr merge --merge`, `git switch main && git pull --ff-only`, end on main; her uncommitted `tabrail-groups.conf` untouched; the `@tabrail_ci_ctl` line in `tmux.conf` beside `@tabrail_ci`): `ctl VERB URL`; the GitHub side parses `https://github.com/OWNER/REPO/actions/runs/ID[/job/JOB]` (anything else: `unknown run URL` and exit 2, story 14 adds the Jenkins side behind the same dispatch) with the same proxy rule as `tabrail-ci/source` and stdin `/dev/null`:
  - `rerun`: `gh run rerun ID --repo OWNER/REPO --failed` for a failed run, plain `gh run rerun` otherwise; prints `restarted REPO RUN`.
  - `cancel`: `gh run cancel ID --repo OWNER/REPO`; prints `stopped REPO RUN`.
  - `detail`: `gh run view ID --repo OWNER/REPO --json jobs` through a jq filter to one `name<TAB>state<TAB>seconds` line per job (and its steps as `job / step` lines), state mapped to `running`, `queued`, `passed`, `failed`, `cancelled`.
  - `log`: `gh run view ID --repo OWNER/REPO --log` last 200 lines; GitHub gives a job's log only once it has finished: for a run in progress it prints `the log appears when the job has finished` (one line, exit 0).
  - Each verb at most 2 `gh` calls; never a token or header on output; the validated URL goes to `gh` as arguments.
- A test of the script with a stub `gh` first on PATH (canned JSON, logs its arguments), no real `gh`, no network; the tabrail side tests with a fake command only.
- README, AGENTS.md (`@tabrail_ci_ctl` in full, the verbs), CHANGELOG.md line and a `Check:` bullet; files under 100 lines (new modules).

**Never:** a real `gh`, Jenkins or network call in a build or test; a stop without `y` (a rerun asks nothing); starting a new build or one with other parameters; a shell string built from a URL; killing what the command detached.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Restart | `r` on a failed run | `restarting NAME…` then the message; command ran once as `rerun URL` | N/A |
| Stop | `c`, then `y` | `stop NAME? y/n`, then `cancel URL` ran once | Esc, `n`, `j`: nothing ran |
| Wrong state | `r` on a running run, `c` on a finished one | a line saying why, nothing ran | N/A |
| In an open run | `c` while its stages show | the same prompt for that run | N/A |
| Failure | fake exits 3 printing `no permission` | `NAME: failed (code 3): no permission` | rows unchanged |
| Hang | fake sleeps past the limit | killed at the limit, `NAME: timed out`, its detached `sleep` lives | N/A |
| Busy | `r` while one runs | `busy: NAME` | N/A |
| No option | `r` with `@tabrail_ci_ctl` unset | `no @tabrail_ci_ctl (README)` | N/A |
| Script, GitHub | stub gh, a run URL | the stub saw the arguments of the verb, the output is the contract's | bad URL: `unknown run URL`, exit 2 |

</frozen-after-approval>

## Code Map

- Story 9's runner (`src/conn/ctl*`, written before this story: read what it left), `ci/job.rs` (82: the read job), `ci/select.rs` and story 12's `ci/open*`, `ci/source.rs:25-43` (`hide`, `refresh`: an early refresh), `ci/screen.rs` (the last row's note/URL/message).
- `test/tabrail-dash-ci-ctl-fake` (story 12) gains `rerun` and `cancel` behaviours (log, print, exit code, hang, detach by files) as story 9's fake has; `tabrail-dash-ci-open-test`.
- `~/Dev/vmConfig/tabrail-ci/` (`source` 33 lines: repo list, proxy :11-14, 8 s timeouts; `runs.jq`; `source-test` 72: the stub style), `tmux.conf:65-66`.

## Tasks & Acceptance

**Execution:**
- [x] tabrail: `r`, `c`, `y` in the CI panel's select code, the message row, the early refresh, the shared runner; `test/tabrail-dash-ci-ctl-test` (sourced half or main), unit tests.
- [x] vmConfig (PR #55, merged): `tabrail-ci/ctl` (+ a jq file), `ctl-test` with a stub `gh`, the `@tabrail_ci_ctl` line.
- [x] `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given the fake command, then `r` ran `rerun URL` once, `c` then `y` ran `cancel URL` once and any other key nothing; wrong states, busy, no option, failure and hang show the matrix's lines.
- Given the stub `gh`, then the script's four verbs call `gh` with the documented arguments, print the contract's output and never a token; an unknown URL is refused.
- Given a hidden page while a command runs, then it finishes unkilled and nothing starts while hidden.

## Verification

**Commands:**
- `cargo test`; the new tabrail test, `tabrail-dash-ci-open-test`, `tabrail-dash-ci-test`, `tabrail-dash-conn-test`, `tabrail-dash-test`, `~/Dev/vmConfig/tabrail-ci/ctl-test` and `source-test`, one at a time -- expected: no FAIL.

**Check (for Lynn, in the CHANGELOG):** reload (Ctrl+Space `r`), then restart one of your own finished runs from the panel and stop one that runs; tmux's environment can differ from your shell's, so first run `tmux run-shell "~/Dev/vmConfig/tabrail-ci/ctl detail URL"` once by hand with a run's URL.

## Implementation Notes

- **Process:** written on a branch stacked on story 12's head (its open view, `Select` and `turn.rs` are what `r` and `c` extend), while the peer's review run of #91 held every test; three read-only reviewers on one diff plus the script, no test by them. Every test ran after the peer's "merged" for #91; the e2e's own first run found one flaw of its own (a question still open swallowed the `r` of the open-run step).
- **The keys** are `ci/select/act.rs` (`act`, `esc`) and `act/plan.rs` (a pure function: run, key, the option's words, width in; `Req` and question or the reason out, so every state is a unit test). The runner is story 9's `src/ctl.rs`, unchanged but for `Ctl::asking()`: `Select.ctl` is read by `Select::input` (`ctl.take` first, `ctl.tick` last), `ci.rs` hides it with the page, `turn::input` turns `ctl.ended` into `Source::soon`, and the last row says `ctl.line()` (`Note::Say` in the list, `Open.msg` in an open run).
- **`@tabrail_ci_ctl` is read through the hub in the turn a `r` or `c` is among the keys** (`Select.cmd`: none read or hub lost says `tmux did not answer`, an unset option `no @tabrail_ci_ctl (README)`): `Select::input` keeps its signature and a `c` and `y` in one read still work.
- **The early refresh** (`Source::soon`): at the end of a command of ours the list is read at once and once more 5 s later (GitHub is slow to show a restart), at most two such reads in an interval (the first draft skipped it for half an interval after a refresh, which left the old state up to 30 s: reviewers).
- **Names:** a message (`NAME: failed (code 3): reason`) names the run by a third of the panel's width, so that the reason is not cut off; the prompt and `restarting NAME…` take what the row has left.
- **Esc:** `Select::esc` converts Esc to a key only where a question is open or a `c` came before it in the batch, and for an open run on a page that is not grown; `Ctl::esc` (story 9) converts on every page that is not grown, which was wrong here (a page that is not grown has no use for the keys' Esc, and the message went with it).
- **A hidden page drops what was typed into the pane** (`Wake::Again` keeps `In` and `Out` only, as the connections panel does): a `c y` sent to the hidden pane ran a stop on show.
- **vmConfig `tabrail-ci/ctl`** (+ `ctl.jq`, `ctl-test`): `detail`, `log`, `rerun` (a `gh run view --json conclusion` first, `--failed` only for a failed run), `cancel`; at most two `gh` calls, gh's stderr apart from its output (a warning on stderr made the first draft rerun every job), `gh timed out` for a timeout, exit 3 when `gh` is missing (the panel words 125 to 127 as `timeout`'s own), a `/job/ID` URL means the whole run. `ctl-test` has a stub `gh` first on PATH that logs arguments, stdin and proxy.
- **Not done / rejected:** the result of a command that ends while the page is hidden says nothing (story 9's `quiet`); a message stays until the next key and hides `stale` and `+N more` meanwhile (the spec's rule); names are cut by characters, not columns.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `Ctl::esc` converts every Esc on a page that is not grown: `opened.rs` and `more.rs` contradict, the message goes with each Esc (edge, gap, blind: high) | high | patch | `Select::esc` has its own rule; both tests say the same |
| a `c y` sent to the hidden pane runs on show (gap: high) | high | patch | `Wake::Again` drops the keys but `In` and `Out`; the e2e sends `k k k c y` to the hidden pane |
| `plan` test with a newline in the URL cannot pass (blind, gap: high) | high | patch | a no-break space (`clean` strips controls, `parse` splits lines) |
| `rerun` takes `gh`'s stderr for the conclusion: a warning makes it rerun every job (blind, edge, gap) | high | patch | stderr in a file of its own; the failure line is its first line |
| `soon` skipped for half an interval: the old state stays up to 30 s (edge, gap) | medium | patch | two early reads an interval at most, and one more after 5 s; unit test |
| a long name cuts the failure reason off; width 0 on the first turn (edge, gap) | medium | patch | short name for messages, long for the prompt (`width - 13`), `width` starts at 80 |
| `target` by row index: a run aging out above the mark restarts the one below (edge) | low | patch | the selected run by its id |
| a `gh` timeout is silent; the `log` branch matched "in progress" in a partial log (blind, edge) | medium | patch | `gh timed out`, the match on gh's stderr only |
| exit 127 is worded by the panel as "could not run"; `jq` needed for `rerun` (blind, edge) | medium | patch | exit 3, `jq` only for `detail` |
| keys that arrive in the hub round trips skip the Esc rule (edge) | low | patch | `esc` again before `input` |
| `.` and `..` as an owner or repo, `.x` as an owner (blind) | low | patch | refused as `unknown run URL` |
| `ctl.jq`: a finished step with no end counted up; fractional seconds (edge) | low | patch | `now` only for a running one, the fraction cut |
| vacuous tests (a move clears the question, Down on the last row, the proxy and stdin of the last call only, the open run's row, the hang's limit) (blind, gap) | medium | patch | rewritten: a `c` question and a run that leaves, Up, a log of every call, `rows == 1`, the fake's own pid gone and 14 s |
| `L=dr` is `tabrail-dash-arrows-test`'s socket (gap) | low | patch | `dx` |
| a detached sleep leaks if the e2e aborts (gap) | low | patch | an EXIT trap kills it |
| README and `ctl.rs` docs name only the connections panel; "a hidden page kills" (gap) | low | patch | reworded |
| a failure that comes while the page is hidden is silent (edge) | low | reject | story 9's `quiet`: a hidden page's results are dropped |
| `[c, Esc]` where `c` is refused turns the grown page's Esc into a key; `[Esc, Esc]` (edge) | low | reject | batches only; the connections panel's `d` is the same |
| the message hides `stale` and `+N more`; no `Say` in `empty()` (edge) | low | reject | the spec: it stays until the next key |
| `r` on a passed run restarts with no question (blind) | low | reject | the spec: a restart asks nothing |
