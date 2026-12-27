---
title: 'The git side of the gate'
type: 'feature'
created: '2026-12-26'
status: 'ready-for-dev'
baseline_commit: '9e94cef'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/push-gate.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the PreToolUse hook sees only the command text: `git push` inside a script, an alias or a form the table misses reaches git unchecked (SPEC CAP-4).

**Approach:** a folder of hooks, `tabrail-gate-hooks/`, that git runs for Claude's processes only: `settings.json`'s `env` (printed by `tabrail-gate setup`, never written by us) sets `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=core.hooksPath`, `GIT_CONFIG_VALUE_0=…/tabrail-gate-hooks`. `core.hooksPath` replaces every hook of a repo, so the folder has one entry per client hook name git runs, each a dispatcher that finds the repo's own hooks folder with the override unset (`env -u GIT_CONFIG_COUNT git rev-parse --git-path hooks`, which honours the repo's own `core.hooksPath`), runs that repo's hook with the same arguments and stdin and its exit status, and for `pre-push` then the gate: with `CLAUDECODE=1` in the environment, the chat's push value (story 2's resolution, `$TMUX_PANE` as the pushing process has it) decides: blocked refuses with the reason (exit 1, the commit stays), once passes and is consumed here, allowed passes. Without `CLAUDECODE` the gate does nothing.

## Boundaries & Constraints

**Always:**
- The repo's own hook runs first and its refusal stands whatever the gate would say; every other hook of a repo still runs for Claude, same arguments and stdin.
- A missing library or broken setup fails open with one stderr line, never a refusal of everything.
- Only `pre-push` has gate logic. `git push --no-verify` passes (documented), a push by Lynn passes, a push with `CLAUDECODE` unset passes.
- Files under 100 lines; tests in a scratch repo with a local bare remote; one at a time, her groups hash around each; README, AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** set `core.hooksPath` in a git config file; edit her git config or `settings.json`; push to a real remote.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Claude, blocked | `CLAUDECODE=1`, env set, `git push` | refused, the commit stays, the remote unchanged | N/A |
| Hers | same, `CLAUDECODE` unset | pushed | N/A |
| Allowed, once | allowed; once | pushed; once pushed one, then refused | N/A |
| Forms | `git -C d push`, a script that pushes | refused | N/A |
| Repo hook refuses | the repo's `pre-push` exits 1, value allowed | refused | N/A |
| Repo hook passes | its `pre-push` writes a marker | the marker is there, the gate then decides | N/A |
| Other hooks | the repo's `pre-commit` | runs under Claude's env, arguments intact | N/A |
| Repo's own path | repo sets `core.hooksPath` to its own folder | that folder's hooks run | N/A |
| Up to date | `git push` with nothing to send | the hook runs with an empty stdin (probed): exit 0, a once stays, `@gate_wait` unchanged | N/A |
| No pane | `CLAUDECODE=1`, no `TMUX_PANE` | the project line, else the global value | N/A |
| Broken | the library missing | pushes, one stderr line | N/A |
| Dry run | `git push --dry-run` with changes | the hook runs with the ref line (probed): refused while blocked, a once is consumed (it cannot tell a dry run), documented in README | N/A |

</frozen-after-approval>

## Code Map

- Story 2's `tabrail-gate` and its resolution file, `tabrail-resurrect.tmux` and `tabrail-claude-keep` (scripts the repo already ships beside the hub), git's client hook names (`githooks(5)`).
- Tests: `test/tabrail-gate-test-git` (sibling of story 2's), a scratch repo and bare remote in the test's temp dir.

## Tasks & Acceptance

**Execution:**
- [ ] The hooks folder and dispatchers, the `pre-push` gate, `tabrail-gate setup` printing the env pairs, tests for every matrix row, README (what is and is not caught), AGENTS.md, CHANGELOG with the `Check:` bullet (the env in `settings.json`, a push in a scratch repo through `env CLAUDECODE=1 …`).

- [ ] Test pins that story 2's mutants left open (tests only, in `test/tabrail-gate-test-forms` or its siblings; no code of story 2 changes): `$TMUX_PANE` without `$TMUX` is no pane (no tmux call, the file decides: AGENTS.md's pitfall); `tmux set -g status off` is free (a tmux `set` needs a `@gate_` word to be refused); a project line whose URL has capitals matches a name in any case, and of two lines for one name the last wins; the usage error of `tabrail-gate` (an unknown first word) exits 1; a merge naming a repo with no owner (`--repo tabrail`) is judged by the global value in a directory whose project line says allowed; a `bash -c` nested five deep counts as a push.

**Acceptance Criteria:**
- Given each row, then git's exit status, the remote's refs and the marker file.
- Given a repo with its own `pre-commit`, then Claude's commit still runs it.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-gate-test`, `test/tabrail-gate-test-git`, `cargo test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
