---
title: 'The git side of the gate'
type: 'feature'
created: '2026-12-26'
status: 'done'
baseline_commit: 'ad7f1e74bdd8755aa210def69125c782599eab79'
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
- [x] The hooks folder and dispatchers, the `pre-push` gate, `tabrail-gate setup` printing the env pairs, tests for every matrix row, README (what is and is not caught), AGENTS.md, CHANGELOG with the `Check:` bullet (the env in `settings.json`, a push in a scratch repo through `env CLAUDECODE=1 …`).

- [x] Test pins that story 2's mutants left open (tests only, in `test/tabrail-gate-test-forms` or its siblings; no code of story 2 changes): `$TMUX_PANE` without `$TMUX` is no pane (no tmux call, the file decides: AGENTS.md's pitfall); `tmux set -g status off` is free (a tmux `set` needs a `@gate_` word to be refused); a project line whose URL has capitals matches a name in any case, and of two lines for one name the last wins; the usage error of `tabrail-gate` (an unknown first word) exits 1; a merge naming a repo with no owner (`--repo tabrail`) is judged by the global value in a directory whose project line says allowed; a `bash -c` nested five deep counts as a push.

**Acceptance Criteria:**
- Given each row, then git's exit status, the remote's refs and the marker file.
- Given a repo with its own `pre-commit`, then Claude's commit still runs it.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-gate-test`, `test/tabrail-gate-test-git`, `cargo test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `tabrail-gate-hooks/hook` (the one dispatcher, 21 lines) with a symlink to it for each of the 25 hook names in githooks(5) whose absence is the same as a hook that succeeds (server-side names too: git does not hand the override to a local remote's receiving side, probed, but the names cost nothing and a transport that did would otherwise skip the remote's own hooks); no link for `push-to-checkout`, `proc-receive` and `fsmonitor-watchman`, where an absent hook differs from one that succeeds, `tabrail-gate-prepush` (`gate_prepush`, sourced for `pre-push` only, 13 lines), `gate_refuse` moved from `tabrail-gate-check` to `tabrail-gate-resolve` (both hooks say the same words), `tabrail-gate setup` (which refuses where the folder has no executable `hook`) also prints the `env` object (`GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_0`, `GIT_CONFIG_VALUE_0` with the path as it is, not shell-quoted: it is no shell text). Tests: `test/tabrail-gate-test-git` and `-git-more` (git run with `CLAUDECODE=1` and the three pairs, a plain throwaway tmux server for the panes, scratch repos with a local bare remote), `test/tabrail-gate-test-pins` (sourced by `-forms`).

Probes (git 2.56.1, scratch repos, no config of hers): `git rev-parse --git-path hooks` with the override unset gives the repo's own `core.hooksPath` as written (relative to where the hook runs, the worktree's top) or `.git/hooks` (an absolute path in a worktree); hooks run in the worktree's top; a local push's receiving side runs the remote's own hooks with `GIT_CONFIG_COUNT` unset (the override does not reach it); `reference-transaction` runs three times per ref update, so a commit runs about ten hooks.

Readings: the override stays in the environment of the repo's own hook (a `post-commit` that pushes is gated too: CAP-4's script case); the gate acts only where `CLAUDECODE` is exactly `1`; a ref line is a non-blank stdin (`IFS= read -r -d ''` reads it once, the repo's hook gets it back by `printf '%s'`, never a here-string that adds a newline); a once is spent only after the repo's own hook passed, by `gate_value push DIR PANE consume` (story 2's one tmux call), after the dry-run rule of the companion (a dry run with changes spends it, a push the remote then rejects has spent it too); a repo that sets our folder as its own `core.hooksPath` is skipped (`-ef`), not looped on; an unreadable library, or one that does not load, fails open with one line, after the repo's own hook (which has already had its say); the project's line is the origin's whichever remote is pushed to; the `once` is spent per hook run (a recursive submodule push or a remote with several push URLs runs the hook more than once); the hook does not mark `@gate_wait` (story 5).

Cost (scratch repo, 100 runs): a hook is bash and one `git rev-parse`, about 4 ms; `git commit --allow-empty` 5.4 ms without the env and about 50 ms with it (ten hooks), commit and push to a local bare remote 23.5 ms and 44 ms. No sidebar code changed, so no ABBA. A `rev-parse`-free fast path (read `.git/config` in bash) would cut it to about 2 ms a hook and diverges from the way the story names for finding the repo's own folder: not done.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap) and the automated security review of the commit (S), one round, over the diff of the scripts, the tests, the docs and `src` (48 kB). Per the spec chat's rule for this story: a finding is acted on where it is a concrete miss of a form in the matrix or a crash, or costs nothing (tests, docs); the rest are known limits.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the docs still say the git side is the next story and that a push `once` lets every push through (blind, edge, gap) | medium | patch | README, CHANGELOG reworded; AGENTS.md's comma splice split |
| a wrong or vanished `GIT_CONFIG_VALUE_0` makes git run no hook at all, the repo's own included, silently (blind, edge) | medium | patch | `setup` refuses where `tabrail-gate-hooks/hook` is not executable; README: a checkout that stays as it is, git 2.31 or newer |
| `setup`'s `env` object is pinned by no test: a wrong key or count would leave the git side inert (gap, blind, edge) | high | patch | `-git-more` reads the three pairs from `setup` and the executable hook at the path |
| the repo's own hooks are looked up in plain clones and with an absolute `core.hooksPath` only: a linked worktree and a relative path from a subdirectory are untested (gap, blind) | high | patch | `-git-more`: a failing `pre-commit` of the main repo stops a commit in its worktree; `.githooks` from `sub/` runs that folder's hook and not `.git/hooks` |
| `$TMUX_PANE` without `$TMUX` is pinned for the PreToolUse hook only (gap) | medium | patch | `-git-more`: a push with a stray `TMUX_PANE`, no tmux call, the file decides |
| the alias form the README claims to catch is untested (blind) | medium | patch | `-git-more`: `alias.p=push`, `git p` refused |
| several refs in one push to the repo's own hook are untested (blind) | low | patch | `-git-more`: two ref lines reach it as they are |
| the test env keeps `CLAUDECODE` and `GIT_CONFIG_*` of a wired chat, and the locale (blind) | medium | patch | `tabrail-test-lib-gate` unsets them and sets `LC_ALL=C` |
| three names, `push-to-checkout`, `proc-receive`, `fsmonitor-watchman`, differ when absent from a hook that succeeds (edge) | medium | patch | no link for them (25 links), a test that they are absent |
| a library that sources with an error leaves `gate_prepush` undefined: the hook exits 127 and git refuses the push (edge) | high | patch | `declare -F gate_prepush` after sourcing, one line and exit 0; a syntax error in `tabrail-gate-prepush` in `-git-more` |
| the advice for a `GIT_CONFIG_COUNT` of one's own contradicts itself, and the lookup of the repo's own folder does not see a pair of the caller's (blind, edge) | low | patch | stderr and README say: number ours after yours and raise the count; README: a `core.hooksPath` set by a pair of one's own is not honoured by the lookup |
| "a push by you passes" and "not caught" are overstated and incomplete (blind, edge) | medium | patch | README: from your own shell (a `!` command in a chat is Claude's process), and `env -u GIT_CONFIG_COUNT`, `git -c core.hooksPath=…`, `git send-pack`, `gh api` named |
| the CHANGELOG Check uses fixed `/tmp` paths and a folder that does not exist before the pull, has no undo and no word on tmux in Claude's sandbox (blind) | medium | patch | a `mktemp` scratch, "after the pull", "nothing to undo" |
| the `once` is spent per hook run: `--recurse-submodules`, several push URLs, a remote group (blind, edge) | low | patch | README says so; the code stays (a stamp per push is more than the matrix asks) |
| the depth cap of the parse is pinned with a push that is a push at any depth (edge) | low | patch | `-pins`: `echo merge` nested three, four and five deep gives 0, 2, 2 |
| `check` with a `&&` chain where `checkp` names the part (edge) | low | patch | the chains of `-git`, `-git-more` and `-pins` are `checkp` |
| the up-to-date check compares git's English words (blind) | low | patch | `LC_ALL=C` in the lib |
| comments call code by story numbers (blind) | low | patch | reworded in `tabrail-gate-prepush` and `-pins` |
| the hook names are a list of git 2.56: a name added later has no link (blind) | low | dismiss | README says so; a check against the installed git's list would test git, not us |
| in a sandbox that cannot reach the tmux socket a chat that has a pane reads `blocked`, whatever the file says, and the refusal does not say why (edge, S) | medium | dismiss | the fail-closed rule of the PreToolUse hook, the spec chat's decision, named in the README; the processes of Claude's Bash tool do reach the tmux socket (the builder's own `tmux` calls from it did), so it should not bite |
| a stalled tmux server hangs the push (edge) | low | dismiss | Claude's Bash call has its own limit; a timeout in `gate_value` would change the story-2 resolution |
| a push to a remote that is not origin is judged by origin's project line (S) | low | dismiss | the spec's project is the repo by its origin; README says so |
| `tabrail-gate-self` does not refuse `GIT_CONFIG_*` or `core.hooksPath` edits (blind) | low | dismiss | the speed bump is for the gate's own settings; `env -u GIT_CONFIG_COUNT` and `git -c` are on the "not caught" list |
| the settings page says `Push gate on` with the hook wired and the git env absent (gap, blind) | low | dismiss | CAP-1 names three reasons (jq, lazygit, the hook); asked of the spec chat whether the env deserves a fourth |
| a global `core.hooksPath` is never exercised (blind) | low | dismiss | the tests isolate the user's git config on purpose; the lookup is one `git rev-parse` that honours it as it honours the repo's |
| pass-through of stdin and exit status of the other hooks, delete and tag pushes (blind) | low | dismiss | `exec` passes both; a delete or tag push has ref lines like any push |
| a once with no pane reads blocked (edge) | low | dismiss | story 2's rule, in the README |
| a `rev-parse`-free fast path would cut a hook from 4 ms to 2 (own measurement) | low | dismiss | diverges from the lookup the story names; the cost is named in the README |

## Verification record

On the final tree: `cargo test --offline` 595 passed + 7, `cargo build --release --offline` ok (the one warning that was there). The shell tests one at a time with the groups file's hash `d42e44bd9c47` unchanged around each: `tabrail-gate-test-forms` 25, `tabrail-gate-test-git` 23, `tabrail-gate-test` 33, `tabrail-settings-test` 21, `tabrail-reader-test` 34, `tabrail-args-test` 11, all rc 0, no FAIL. Matrix rows: Claude blocked, Hers, Allowed and once, Forms, Repo hook refuses, Repo hook passes, Other hooks, Repo's own path, Up to date, No pane, Broken, Dry run: each has a check in `-git` or `-git-more`; the pins of the second task are in `-forms` through `-pins`. Run only on throwaway servers and in scratch repos with a local bare remote; no `settings.json` or git config of hers read or written, `tabrail-gate` never run bare; no push to a real remote. Not run: the git side in a real Claude Code (it is wired at go-live), the page on her real tmux, mutants (the spec chat's).

