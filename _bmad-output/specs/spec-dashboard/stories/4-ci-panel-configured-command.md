---
title: 'The CI panel from a configured command'
type: 'feature'
created: '2026-12-16'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Running CI is looked up run by run in other places; no page lists what is running and what just failed (SPEC CAP-3, CAP-6).

**Approach:** The CI pane runs a mode of the `tabrail` binary that, while the page is shown, runs the command named by the global option `@tabrail_ci` every 30 s and lists its runs: a running mark, name, branch or PR, stage where the source has one, elapsed time counted each second from the run's start, the result of a finished run for 15 minutes. The command prints one run per line, tab-separated, source-agnostic: `id`, `name`, `ref`, `stage` (may be empty), `start` (epoch seconds), `state` (`running`, `queued`, `passed`, `failed`, `cancelled`), `url`. A command that hangs (timeout) or fails marks its rows `stale` with their age. `j`/`k` and the arrows move `❯`; `Enter` shows the selected run's URL on the panel's last row.

The default source is the script `~/Dev/vmConfig/tabrail-ci/source`: per repo of `~/Dev/vmConfig/tabrail-ci/repos` (one `owner/repo` per line) it runs `gh run list --repo R --json databaseId,workflowName,displayTitle,headBranch,status,conclusion,startedAt,createdAt,url` and maps `status` and `conclusion` to the states, all runs, not only Lynn's. Login shells already export the corporate proxy (`/etc/profile.d/proxy.sh`: fabaproxylnz, where github.com is CONNECT 403), so the script always sets `http_proxy`, `https_proxy`, `HTTP_PROXY` and `HTTPS_PROXY` to `http://127.0.0.1:8118` and `NO_PROXY=` for `gh`, as `withproxy` in `~/Dev/vmConfig/.zshrc` does: `TABRAIL_CI_PROXY` overrides the URL (empty: leave the environment as it is), and when `CLAUDE_CODE_HOST_HTTP_PROXY_PORT` is set (the Claude Code sandbox injects its own proxy) it leaves the environment alone. `gh auth` holds the token; a repo that fails prints nothing and the script exits non-zero after the others.

## Boundaries & Constraints

**Always:**
- Std-only Rust has no TLS: the command does the fetching; credentials stay in its own tool (`gh auth`), never in a tabrail file, the repo, the journal or on screen.
- A slow or failing command never blanks or stalls the page or another panel; hidden page: nothing runs. The pane runs `stty -ixon icrnl`, reads whole escape sequences and marks `❯` only while it holds the keyboard (story 1's key).
- Tests use a fake command (`test/tabrail-dash-ci-fake`) and, for the vmConfig script, a stub `gh` on `PATH`; no test or build contacts a real CI, `gh`, GitHub or a company service (CLAUDE.md), none runs on the default socket. Do not query the 4teamwork repos to check anything.
- `repos` is seeded from local checkouts only: the folders under `~/Dev` that hold `.github/workflows` and a github.com `origin` (`git remote get-url origin`); no network. One line per origin: checkouts that share one (`k8s.opengever.sg` and `-collabora`, `k8s.saas.apps` and `-collabora`) count once, or every run shows twice.
- vmConfig is Lynn's live config (`~/.tmux.conf` links into it): its change goes on a branch `lde/tabrail-ci`, committed, pushed, merged by PR (CLAUDE.md), then `git switch main && git pull --ff-only` there; it ends on main, never switched back. Its test runs like `journal-reader/start-test`.
- Files under 100 lines; `@tabrail_ci` into AGENTS.md's option list; README (the line format, the option, the keys) and CHANGELOG.md.

**Never:** retry, cancel or open a run; history or graphs; storing a token; a Jenkins source (the format admits one later).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Rows | fake prints 3 running, 1 failed | 4 rows, elapsed counting each second | N/A |
| Finish | a run turns done | its result within one refresh | N/A |
| Hang | fake sleeps past the timeout | rows stay, `stale 2m` | other panels keep updating |
| Fail | fake exits non-zero | as a hang | N/A |
| No option | `@tabrail_ci` unset | one line saying so | N/A |
| Keys | `j`, `k`, `Enter` with the keyboard in the pane | `❯` moves; the URL on the last row | no rows: nothing |
| Hidden | page not shown | no command runs | N/A |
| One repo down | stub `gh` fails for one repo | the other repos' runs show, the script exits non-zero | rows stale |

</frozen-after-approval>

## Code Map

- `src/main.rs`, `src/shown.rs`, `src/draw.rs`, `src/input.rs` -- mode switch, shown/hidden, changed-lines drawing, keys; story 2's agents mode is the pattern, and it dials the session's hub (`src/link.rs`), no control client of its own, no `@sidebar`.
- `test/tabrail-chat-fake` -- how a test fakes `claude`; the model for the fake CI.
- `~/Dev/vmConfig/journal-reader/start`, `start-test` -- the layout and test style for the new `tabrail-ci/` folder.
- `test/tabrail-test-lib`, `tabrail-dash` (story 1).

## Tasks & Acceptance

**Execution:**
- [ ] new `src/ci*.rs` -- run the command with a timeout, parse, rows, stale, elapsed, keys.
- [ ] `tabrail-dash` -- the CI pane starts the mode.
- [ ] `test/tabrail-dash-ci-fake`, `test/tabrail-dash-ci-test` -- the matrix rows, keys only.
- [ ] `~/Dev/vmConfig/tabrail-ci/source`, `repos`, `source-test` -- the default source, on its own branch and PR there.
- [ ] `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given the fake printing 3 running and 1 failed run, then 4 rows show and the elapsed times count each second; one run done shows its result within one refresh.
- Given a hanging or failing fake, then its rows read `stale` with an age and the agents and system panels keep updating.
- Given the page hidden, then no CI command process exists.
- Given the keyboard in the panel and no mouse event, then `j` and `k` move `❯` and `Enter` shows the run's URL.
- Given the stub `gh` printing two in-progress runs and one failed, then `source` prints three lines of the format above; `source-test` passes.
- Given a caller whose environment carries the corporate proxy, then the stub `gh` sees the privoxy URL; with `TABRAIL_CI_PROXY=` it sees the caller's; with `CLAUDE_CODE_HOST_HTTP_PROXY_PORT` set it sees the caller's.
- Given the seeded `repos`, then no origin appears twice.

## Verification

**Commands:**
- `cargo build --release --offline` and `cargo test --offline` -- expected: no warnings, pass.
- `./test/tabrail-dash-ci-test`, `tabrail-dash-agents-test`, one at a time; `~/Dev/vmConfig/tabrail-ci/source-test` -- expected: no FAIL.
