---
title: 'The sidebar corrects Claude state from its session record'
type: 'bugfix'
created: '2026-12-07'
status: 'done'
route: 'dispatch'
review_loop_iteration: 1
context:
  - '{project-root}/_bmad-output/specs/spec-claude-stale-state/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-claude-stale-state/state-rules.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A tab shows `… 17m` for a Claude at its prompt or `● waits` after the question is gone, because no hook reports some endings (Esc while Claude streams); background agents after the turn are invisible; the new `failed` state has no look (SPEC CAP-2, CAP-5, CAP-6).

**Approach:** The sidebar already reads Claude's session records every redraw for PR #54's `⚙ shell`; it now keeps every record's status and time per pane and applies `state-rules.md`'s "Sidebar override" table, display only.

## Boundaries & Constraints

**Always:**
- The table's rows in order, first match wins, no match = today's status. "Newer" = `@claude_at` set and numeric, `statusUpdatedAt` (ms → s) later than it, and at least 3 s old.
- Records found as `src/shell.rs` finds them today (config dir, the pane from `tmux`, a parked chat via `parkedJobId` → `jobId`, records in any order, garbage skipped). A record without `status` or with an unknown one counts as no record.
- `failed`: `✗ <@claude_took>` in the `fail` colour, never overridden. `⧉ agents` and `⚙ shell` in `busy`, `◇` in `dim`, time with `model::ago`.
- `@claude_at` appended at the end of `model::FIELDS` (indexes in use stay).
- Files under 100 lines: `src/model.rs` is at 94, so `status()` moves to its own file with its tests.
- Tests on throwaway tmux servers and a temp `CLAUDE_CONFIG_DIR` only.

**Never:** Write any `@claude*` option or a record; change the hook or settings.json (story 1); change `tabrail-jump` (story 3); spawn a process per redraw; read the pane's screen or title for state.

## I/O & Edge-Case Matrix

Now 1000; `A` = `@claude_at`, `Rt` = record time in s.

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Esc mid-answer | thinking, A 900, R idle Rt 990 | `◇` | Rt 998: `… <since>` until 1001 |
| Record older | thinking, A 900, R idle Rt 800 | `… <since>` | N/A |
| No `@claude_at` | thinking, A unset, R idle Rt 990 | `… <since>` | non-numeric A: same |
| Prompt escaped | waiting, A 900, R idle Rt 990 | `◇` | N/A |
| Prompt approved | waiting, A 900, R busy Rt 990, since 700 | `… 5m` | N/A |
| Agents after turn | done, took 2m, R busy Rt 760 | `⧉ agents 4m` | Rt 999: `✓ 2m` |
| Shell after turn | done, R shell Rt 760 | `⚙ shell 4m` (PR #54) | Rt 0: `⚙ shell` |
| Turn ended, shell | running, A 900, R shell Rt 990 | `⚙ shell 10s` | N/A |
| API error | failed, took 3m0s, R busy | `✗ 3m0s` in fail colour | N/A |
| Question wins | waiting, A 900, R waiting | `● waits` | N/A |
| Not running | done, R busy, program zsh | `` (as today) | N/A |
| No record | thinking, no record for the pane | today's status | N/A |

</frozen-after-approval>

## Code Map

- `src/shell.rs` (53) -- reads `sessions/*.json`, maps pane → time for status `shell` only; `field`/`number` parse `"key":"value"` and `"key":123`. Generalize to pane → (status, time); renaming it to `record.rs` fits its new job.
- `src/shell/tests.rs` (56) -- record parsing tests, plus `the_tabs_status` (status with a shell), which moves with `status()`.
- `src/model.rs` (94) -- `FIELDS` (23 names; `@claude` 7, `@claude_since` 8, `@claude_took` 9, `pane_current_command` 17), `Tab.shell`, `tabs()`, `ago()` (also used by `timer.rs`), `status()`.
- `src/frame.rs:70-71` -- reads the records every redraw and sets them on the tabs.
- `src/row.rs:12` -- calls `model::status`; `src/draw.rs:23-24` the colours (`busy`, `fail`, `done`, `wait`, dim).
- `tabrail-test-lib` -- throwaway servers `t`/`o`, `check`, `settle`, `side`, `cleanup`; exports `XDG_STATE_HOME` to `$T/state` the same way a test can export `CLAUDE_CONFIG_DIR`.
- `tabrail-jump-test:16-21` -- `state` and `stand` (stand-in Claude: `exec -a claude sleep 1d`), to copy.
- `README.md` -- status bullet (~84-88), hook's optional inputs (~219-223), Files table (`shell.rs` entry, test rows).

## Tasks & Acceptance

**Execution:**
- [x] `src/shell.rs` → record reader -- every record's status and time per pane, PR #54's lookup rules kept -- CAP-5, CAP-6.
- [x] `src/model.rs` -- `@claude_at` field; `Tab` carries the record; `status()` out to its own file.
- [x] new status file -- the table, `failed` included -- CAP-2, CAP-5, CAP-6.
- [x] `src/frame.rs` -- wire the record per tab.
- [x] tests -- record parsing (all statuses, parked chat, odd records) and one unit test per I/O row.
- [x] `tabrail-claude-test` (new, committed, under 100 lines) -- `tabrail-test-lib`, temp `CLAUDE_CONFIG_DIR` exported before the servers start, a stand-in Claude tab: thinking with `@claude_at` now, then an idle record for its pane written 1 s later turns its row to `◇` within 6 s with no hook or buffer touched; done plus a busy record shows `⧉ agents`; failed shows `✗`.
- [x] `README.md` -- status bullet (`✗ 3m` failed, `⧉ agents 4m`, the record correcting a stale working or waiting state), optional inputs (`failed`, `@claude_at`, `@claude_error`), Files table.

**Acceptance Criteria:**
- Given the repo, when `cargo test --offline` runs, then every test passes.
- Given `./tabrail-claude-test` run alone, then every line reads `ok`, it exits 0, and no server is left on its sockets.

## Verification

**Commands:**
- `cargo build --release --offline && cargo test --offline && wc -l src/*.rs src/*/*.rs | sort -n | tail -3` -- expected: builds, tests pass, every file under 100 lines.
- `./tabrail-claude-test` -- expected: all `ok`, exit 0; `git -C ~/Dev/vmConfig diff --stat tabrail-groups.conf` unchanged by the run. Never two tabrail tests at once.

## Implementation Notes

- `src/shell.rs` became `src/record.rs` (`git mv`, so the history follows) and now returns pane ->
  (status, seconds) for every record instead of a time for `shell` alone. Its lookup rules are
  untouched: the config dir, the pane out of `tmux`, a parked chat through `parkedJobId` -> `jobId`,
  records in any order, garbage skipped. A `KNOWN` list holds the four statuses Claude writes, and
  anything else -- or a record with no `status` -- counts as no record, as the Boundaries ask.
- `status()` moved to `src/status.rs` with its own tests. It needed the tab's raw fields, which were
  private to `model.rs`; rather than make them public the Tab grew one accessor, `field(i)`, which
  also returns "" for a short line instead of panicking. `@claude_at` is FIELDS index 24, appended, so
  every index already read by number stayed where it was.
- `src/model.rs` is 67 lines and `src/status.rs` 69, so the move fixed the 94-line crowding the story
  worried about. `src/status/tests.rs` came out at 106 and was trimmed to 98.
- **The table's rows are disjoint except the first.** Walking it, no two rows can match the same
  (state, record) pair: the `done`/`idle` rows and the working/waiting rows cannot both apply, and
  `busy` splits by state. So "first match wins" is load-bearing only for `failed`, which matches any
  record and therefore has to be checked before the record is consulted at all. That is how it is
  written, and a mutation that moves it later fails one test.
- **What an older hook changes, corrected after review.** `newer` needs `@claude_at`, which only
  story 1's hook writes, so against the hook as it was a record cannot touch a working or waiting
  state: the `◇` correction waits for that Claude to restart. The `done`/`idle` rows never needed
  `@claude_at` though, so `⧉ agents` **is** new for a tab whose Claude has not restarted, where
  before this story only a `shell` record was read. An earlier version of this note claimed the
  behaviour was PR #54's exactly; it is not, and the test now pins both halves.
- Mutations, each reverted after: dropping `newer`'s 3-second guard, dropping its `@claude_at`
  requirement, letting an older record win, moving the `failed` check later, and dropping the agents
  row's own 3-second guard each fail exactly the test for that rule (1, 2, 1, 1 and 1 failures).
  Over the integration test, deleting the whole record block from `status()` fails its ◇, `⧉ agents`
  and `⚙ shell` checks, so that test observes the override rather than the states around it.
- `test/tabrail-claude-test` is 57 lines. It needs `default-shell /bin/bash` for `exec -a claude`, as
  `tabrail-jump-test` does, and it exports `CLAUDE_CONFIG_DIR` before `serve` so the sidebars inherit
  it. Its strongest check is the cheapest one: the `@claude*` options are compared before and after
  the row changes to ◇, which is what "display only" means in practice.
- The record's time is read from `statusUpdatedAt` in milliseconds and divided once, in `record.rs`,
  so every rule above works in seconds and the matrix's numbers are the numbers in the tests.

## Review Triage Log

One blind-hunter pass over the merged-in commits, read-only (no suite, no tmux: this session owns the
sockets). It traced all 12 matrix rows and their error cells by hand and found the code faithful to
every one, so everything below is outside what the tests look at. Two findings were verified by
running them before being accepted.

**Patched**

| # | Claim | Verdict | What was done |
|---|---|---|---|
| 1 | The agents row ignores `record.rs`'s own "0 means the record does not say" sentinel, so a record with no `statusUpdatedAt` renders `⧉ agents 499144h4m` | confirmed by running it: `rt` 0 on a `done` tab gave `⧉ agents 16m` at the tests' now of 1000, i.e. the full epoch in production | Both the shell and agents rows now go through one `held(icon, rt)` helper that prints the icon alone when `rt` is 0, which is what the matrix already specifies for the shell row's `Rt 0` cell. A test covers both. |
| 2 | Every suite but `tabrail-claude-test` lets the user's live Claude records steer its sidebars: the lib isolates `XDG_STATE_HOME` but not `CLAUDE_CONFIG_DIR`, and a live record names a pane id a throwaway server reuses | confirmed by inspection; the pane ids in her live records overlap the range the bigger suites reach | One line in `test/tabrail-test-lib` exports `CLAUDE_CONFIG_DIR` into the temp dir, which removes the class rather than the instance. |
| 3 | The "too fresh" check races the 3-second guard it tests: a single-shot assertion 2 s after the write | confirmed by reading; `settle 2` lands 2 s from a write whose sub-second remainder can push `now - rt` to 3 | `settle 1`, so the guard cannot have expired. The check after it is the positive control that redraws happen at all. |
| 4 | The story's own backward-compatibility note was wrong about the `⧉ agents` row | confirmed by running it: no `@claude_at`, a `busy` record 240 s old on a `done` tab gives `⧉ agents 4m` | Note corrected above, and the regression test now pins both halves instead of only the seven working and waiting states. |
| 5 | `README.md` still read "`model.rs` tabs and status" after `status()` moved out | confirmed | Fixed, and `status/tests/edges.rs` named beside it. |

**Deferred, and one of them is a frozen rule**

| # | Claim | Verdict |
|---|---|---|
| 6 | `rt > a` compares whole seconds, so a record written later in the same second as the hook's last write never becomes newer, and never will: the row keeps `… 17m` for good, which is the bug this story exists to fix | **Confirmed as reasoning, and not mine to fix.** state-rules.md freezes the rule as "`Rt > A`". `rt >= a` would close it, and the reviewer walked the three affected arms for `rt == a` without finding a case where `>=` fires wrongly. It trades a rare permanent stale state for a theoretical same-second misread, which is Lynn's call, not an implementation detail. The window is the sub-second remainder after a tool result, so it is rare; the consequence lasts until the next prompt. |
| 7 | No staleness bound, and two records claiming one pane resolve by `fs::read_dir` order, so which wins changes between redraws | Confirmed, needs a hard kill or a crash to reach (all live records on this machine belong to live pids). The Boundaries freeze the lookup as "records found as `src/shell.rs` finds them today", so both a liveness check (the file name is the pid, and AGENTS.md prescribes `[[ -d /proc/PID ]]`) and a highest-`statusUpdatedAt` tie-break are changes to that rule. |
| 8 | A torn read of a record mid-write yields a valid but tiny `statusUpdatedAt`, which finding 1's fix does not cover: `rt` 1 still renders a huge age | Plausible, unsettled. It depends on whether Claude writes those files atomically; `inotifywait -m -e create,moved_to,modify ~/.claude/sessions` over a few turns answers it, and a `moved_to` per update means atomic and the path is theoretical. An upper bound on `now - rt` would cover it either way, but is not in the matrix. |
| 9 | A fifo named `*.json` in the sessions dir blocks the visible sidebar's redraw for good; a huge file is read per redraw | Confirmed by reading, needs a hostile or very odd file, and the same `read_to_string` shape predates this story. |

**Noted, no action: the contract says so**

- `⧉ agents <now - Rt>` is the age of the record's *status*, not of the agents, so a session that went
  `busy` at the turn's start reads `⧉ agents 4m` for agents 10 s old. Matrix row 6 specifies exactly
  that (took 2m, Rt 760 predating the turn), so it is the contract.
- `✗ 3m0s` for a failed turn and `✗ 2` for a command's exit code share the glyph and the colour. They
  can never appear on one row (the exit-code branch needs `claude` not to be the foreground program),
  and the hook always writes a unit, so the suffix tells them apart.
