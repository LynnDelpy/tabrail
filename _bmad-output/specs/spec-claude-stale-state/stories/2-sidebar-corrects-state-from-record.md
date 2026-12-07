---
title: 'The sidebar corrects Claude state from its session record'
type: 'bugfix'
created: '2026-12-07'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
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
- [ ] `src/shell.rs` → record reader -- every record's status and time per pane, PR #54's lookup rules kept -- CAP-5, CAP-6.
- [ ] `src/model.rs` -- `@claude_at` field; `Tab` carries the record; `status()` out to its own file.
- [ ] new status file -- the table, `failed` included -- CAP-2, CAP-5, CAP-6.
- [ ] `src/frame.rs` -- wire the record per tab.
- [ ] tests -- record parsing (all statuses, parked chat, odd records) and one unit test per I/O row.
- [ ] `tabrail-claude-test` (new, committed, under 100 lines) -- `tabrail-test-lib`, temp `CLAUDE_CONFIG_DIR` exported before the servers start, a stand-in Claude tab: thinking with `@claude_at` now, then an idle record for its pane written 1 s later turns its row to `◇` within 6 s with no hook or buffer touched; done plus a busy record shows `⧉ agents`; failed shows `✗`.
- [ ] `README.md` -- status bullet (`✗ 3m` failed, `⧉ agents 4m`, the record correcting a stale working or waiting state), optional inputs (`failed`, `@claude_at`, `@claude_error`), Files table.

**Acceptance Criteria:**
- Given the repo, when `cargo test --offline` runs, then every test passes.
- Given `./tabrail-claude-test` run alone, then every line reads `ok`, it exits 0, and no server is left on its sockets.

## Verification

**Commands:**
- `cargo build --release --offline && cargo test --offline && wc -l src/*.rs src/*/*.rs | sort -n | tail -3` -- expected: builds, tests pass, every file under 100 lines.
- `./tabrail-claude-test` -- expected: all `ok`, exit 0; `git -C ~/Dev/vmConfig diff --stat tabrail-groups.conf` unchanged by the run. Never two tabrail tests at once.
