---
title: 'The CI panel from a configured command'
type: 'feature'
created: '2026-12-16'
status: 'done'
baseline_commit: '4127e5f1139694ddb0b815bd145c762f05929ea0'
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

The default source is the script `~/Dev/vmConfig/tabrail-ci/source`: per repo of `~/Dev/vmConfig/tabrail-ci/repos` (one `owner/repo` per line) it runs `gh run list --repo R --json databaseId,workflowName,displayTitle,headBranch,status,conclusion,startedAt,createdAt,url` and maps `status` and `conclusion` to the states, all runs, not only Lynn's. Login shells already export the corporate proxy (`/etc/profile.d/proxy.sh`: the corporate proxy, where github.com is CONNECT 403), so the script always sets `http_proxy`, `https_proxy`, `HTTP_PROXY` and `HTTPS_PROXY` to `http://127.0.0.1:8118` and `NO_PROXY=` for `gh`, as `withproxy` in `~/Dev/vmConfig/.zshrc` does: `TABRAIL_CI_PROXY` overrides the URL (empty: leave the environment as it is), and when `CLAUDE_CODE_HOST_HTTP_PROXY_PORT` is set (the Claude Code sandbox injects its own proxy) it leaves the environment alone. `gh auth` holds the token; a repo that fails prints nothing and the script exits non-zero after the others.

## Boundaries & Constraints

**Always:**
- Std-only Rust has no TLS: the command does the fetching; credentials stay in its own tool (`gh auth`), never in a tabrail file, the repo, the journal or on screen.
- A slow or failing command never blanks or stalls the page or another panel; hidden page: nothing runs. The pane runs `stty -ixon icrnl`, reads whole escape sequences and marks `❯` only while it holds the keyboard (story 1's key).
- Tests use a fake command (`test/tabrail-dash-ci-fake`) and, for the vmConfig script, a stub `gh` on `PATH`; no test or build contacts a real CI, `gh`, GitHub or a company service (CLAUDE.md), none runs on the default socket. Do not query the company-org repos to check anything.
- `repos` is seeded from local checkouts only: the folders under `~/Dev` that hold `.github/workflows` and a github.com `origin` (`git remote get-url origin`); no network. One line per origin: checkouts that share one (`repo-a` and `repo-a-alt`, `repo-b` and `repo-b-alt`) count once, or every run shows twice.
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
- [x] new `src/ci*.rs` -- run the command with a timeout, parse, rows, stale, elapsed, keys.
- [x] `tabrail-dash` -- the CI pane starts the mode.
- [x] `test/tabrail-dash-ci-fake`, `test/tabrail-dash-ci-test` -- the matrix rows, keys only.
- [x] `~/Dev/vmConfig/tabrail-ci/source`, `repos`, `source-test` -- the default source, on its own branch and PR there.
- [x] `README.md`, `AGENTS.md`, `CHANGELOG.md`.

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

## Implementation Notes

- **Process:** implemented inline, not through the step-03 subagent (a subagent given only the spec would run the tests, which here run one
  at a time with the groups file hashed around each). The three reviewers are read-only subagents: none ran a test.
- **`tabrail --ci`** (`src/ci.rs`, `ci/`): a mode of the binary as the agents panel is, on the session's hub, no `@sidebar`, no sleep named as the
  binary. `prog ci` in `tabrail-dash` runs it when the binary is newer than `src/ci.rs`, else the placeholder (`tabrail-dash-panel`, now only that
  fallback and the stand-in of `tabrail-dash-test`). `Shown::look` (shown.rs) follows the notes before the panel's loop waits, so a page hidden
  kills the command before the loop blocks; hidden, nothing else runs.
- **The command:** `sh -c` on `@tabrail_ci` in a process group of its own, output read by a thread (4 MiB at most), killed with its children
  at two thirds of the interval (`@tabrail_ci_every`, 30; the extra option is how a test gets a refresh in seconds) and when the page is hidden
  (`Job`'s drop). `Source` starts one command at a time, reads both options when it starts one, forgets its rows when `@tabrail_ci` changes.
- **Stale, partial answers (not in the spec):** exit zero means the output is the whole picture. A non-zero exit still updates the runs it
  printed and keeps the rest (a repo that is down for good must not freeze the panel); a timeout keeps all. Either marks `stale`, with the age of
  the last zero exit (`stale 2m`), also when no answer came for twice the interval; no answer ever shows why on the last row.
- **Finished runs:** the format has no end time, so a run is finished from the refresh that saw it so, and one never seen running from its
  `start`: a failure that is 20 minutes old when the page first opens does not show.
- **Last row:** `stale`, why, `+N more`; Enter's URL replaces it until the next move or the run's disappearance.
- **Focus mark late:** a key that came in during the panel's own `ask`s sat in `t.keys` for the whole tick (1 s): `❯` after Alt+e appeared a
  second late. The loop now waits only when nothing is pending. The agents panel has the same shape at 500 ms: left alone, noted below.
- **vmConfig (`tabrail-ci/`, own branch `lde/tabrail-ci` in a worktree, never switching her live checkout):** `source`, `runs.jq`, `seed`,
  `repos` (seeded from local checkouts, one per origin), `source-test`, `seed-test`. Stub `gh` only. Off until `@tabrail_ci` names it; tmux.conf
  is not touched.
- **Tests:** `tabrail-dash-ci-test` (+ `-keys`, `tabrail-dash-ci-fake`); story-1 tests that read the CI placeholder (`tabrail-dash-test`'s told
  checks, `-restore`, `-edge`'s old-binary case) now swap in the stand-in or expect `tabrail --ci`.
- **Left:** the agents panel's 500 ms wait with a key pending; grown panel and click (story 5); the URL is cut at the panel's width.

## Review Triage Log

Three layers (blind, edge-case, verification-gap) on one diff; every finding grouped by root cause, "patch" is done in this branch. The first
diff file lacked the tracked changes (a failed pathspec): rewritten and the two layers still running re-read it; the blind layer saw the first one.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the patch under review lacked the wiring and docs | false | none | a pathspec of mine failed; the diff was rebuilt (32 files) and re-read by edge-case and verification-gap |
| `one "$repo" "$((++n))" &` counts n in the background shell: every repo writes `$T/1` | high | patch | `n=$((n + 1))` before the fork; `source-test`'s one-repo-down case has two repos with runs (11 and 1 lines) |
| `command -v gh jq` is true if either exists | low | patch | `gh` and `jq` each checked; `source-test` runs with no jq: exit 127 and the message |
| a command that prints lines of which none is a run (error page, other format) exits 0 and wipes the rows, reading fresh | high | patch | `parse::answer`: output with lines and no run is a failure (stale); nothing printed stays an answer of no runs; unit-tested |
| a command killed by SIGKILL leaves `mktemp` dirs (every hide during a refresh); `kill` blocks the draw loop | medium | patch | TERM to the group, KILL a second later, from a thread, `sh -c kill`; `source-test`: TERM leaves no temp dir; `job` test: a TERM trap runs |
| a panel ended by a signal or `respawn-pane -k` leaves its command running | medium | patch | the command runs under `timeout -k 1 LIMIT+3`; `job` test: a forgotten job's command ends at the fuse |
| output over 4 MiB hangs the command (nobody reads) or counts as the whole picture | medium | patch | read 4 MiB + 1, the rest to a sink, over the cap is a failure; tested with `head -c 5000000` |
| a repo that fails for good keeps the panel stale and never drops runs, `runs` never pruned | medium | patch/defer | finished runs past 15 minutes are pruned in `update`; a live run of a repo that is down stays `running` (stale) by the matrix row "One repo down: rows stale", the rest in `deferred-work.md` |
| script limit 15 s with eight at a time over 13 repos can pass the panel's 20 s and lose all output | medium | patch | `TABRAIL_CI_TIMEOUT` default 8 s: two waves fit; documented in `source` |
| `@tabrail_ci_every` huge overflows, a clock stepped back waits an hour | low | patch | 1 to 86400, else 30; a `next` more than one interval away starts at once |
| `@tabrail_ci_every` 0 and the command switch/unset were never tested; `source.rs` had no tests | medium | patch | e2e: another command (old rows gone, why on the last row), unset (the line, no command), every 0 (one start in 12 s); `source/tests.rs` for `settle` and `note` |
| the stale checks pass through the age rule (2x the interval) with the failure marking removed | medium | patch | `Source::settle` is pure; unit tests assert `stale` right after a timeout and a failure, `first`/`down` with no good answer |
| the reply of `display -p 'ci E C'` loses its trailing blanks if the hub trims, so an unset option leaves the old command | medium | patch | `E\|C`: always a bar; the e2e unset check |
| the 1 s tick wait with a key pending (`❯` late) not pinned; checks allow 2.8 s | medium | patch | `KS=0.6`, no `until_` on the Alt+e, Enter and Alt+e twice checks |
| `follow(height - 1)` against the screen's body never run together; no scroll in e2e | medium | patch | e2e: 20 runs, `j` past the end: `❯` on the last body line, `+N more` |
| `widths()` counts 8 fixed columns, the row has 9: a full row loses its last column to `\e[K` | low | patch | 9; unit test: no line reaches the pane's last column at widths 24 to 100 |
| `+N more` counts rows below the view only; `stale` text not cut to the width | low | patch | `rows - body` (rows without room above and below); the left text cut to what `+N more` leaves |
| an escape in `stage` unpinned | low | patch | the test of control characters has one in the stage |
| a finished run with a start in the future never expires | low | patch | `start.min(now)` |
| zero-padded seconds (`08`) break the bash arithmetic of the time checks; `% 60` hides a rollover | medium | patch | `secs` prints decimal, the tick check works modulo 60 |
| the job tests read an empty pid file | low | patch | `wait_for` reads until the line is whole |
| a jq error half way leaves the first rows of a failed repo in the output | low | patch | the repo's file is emptied when it fails; `source-test` |
| `neutral` shows as failed, `action_required` too | low | patch | neutral is passed, action_required cancelled (not red); `source-test` |
| "a token is never printed" cannot fail (the stub never echoes it) | low | patch | replaced by the static check it can make: no `GH_TOKEN`, `auth token`, tracing |
| the command's stderr is not shown | medium | defer | the spec's mark is `stale` with an age; a reason needs a bounded stderr read and a rule for what may reach the screen |
| every shown dashboard polls on its own: ~1500 gh calls an hour, rate limit not told apart | medium | defer | no shared cache across sessions; one session at a time today |
| `gh run list` has the 20 latest runs; an older running one is not listed | medium | defer | the story names the command; `--status` calls would list every live run |
| a page hidden between `look` and `wait` leaves a command to its limit | low | reject | microseconds wide, bounded by the fuse (limit + 3 s); a hook in `Shown::wait` is more than a correction (deferred entry names it) |
| wheel and mouse reporting untested | low | defer | the CI tests send no mouse event (CAP-6); the parse is `input/tests.rs`'s |
| two sources reusing an `id` lose a run | low | false | the format says `id` is the run's: README now says unique; gh's `databaseId` is global |
| bidi and zero-width characters, double-width names miscount columns | low | reject | CI names are ASCII; a width table is more than a correction |
| Enter only shows the URL (no copy, no open), click does not select, no PageUp/Home | low | reject | the intent excludes opening a run; a click is story 5; the agents panel moves by one too |
| `ref` is "branch or PR" but the gh source gives branches; `displayTitle` unused | low | false | the format admits both; the story names the fields |
| README says privoxy for a public repo | low | false | the story file itself and the peer's brief name it; no host or address of hers is in a tabrail file |
| the agents panel's 500 ms wait with a key pending | low | defer | same shape as the CI fix, not this story's code |

