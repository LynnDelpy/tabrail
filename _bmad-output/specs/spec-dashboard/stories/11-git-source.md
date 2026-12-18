---
title: 'The default git source in vmConfig'
type: 'feature'
created: '2026-12-18'
status: 'ready-for-dev'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/stories/10-git-panel.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The git panel (story 10) shows what a source command prints; Lynn's machine needs the source that knows her GitHub and her checkouts (SPEC CAP-10).

**Approach:** `~/Dev/vmConfig/tabrail-git/source` prints the line format of story 10: her open pull requests from one `gh` GraphQL call, and the local repos with work to do from `git status`, never fetching. `tmux.conf` sets `@tabrail_git` to it. Machine-specific, so it lives in vmConfig beside `tabrail-ci/`, not in the public repo.

## Boundaries & Constraints

**Always:**
- One `gh` call per refresh: `gh api graphql` with two aliased searches (`is:pr is:open author:@me archived:false` and `is:pr is:open review-requested:@me archived:false`, `first: 50`), asking number, title, url, createdAt, isDraft, reviewDecision, the repository's nameWithOwner and the last commit's `statusCheckRollup.state`. State: a review-requested one is `review`; hers is `failing` when the rollup is FAILURE or ERROR, `changes` when CHANGES_REQUESTED, `approved` when APPROVED, `pending` while the rollup is PENDING or EXPECTED, `draft` for drafts, else `open`. If `@me` is not accepted in a GraphQL search (check `gh api graphql --help` and gh's docs offline: nothing in a build or test contacts GitHub), read the login once and cache it in `$XDG_CACHE_HOME`, one more call per day, not per refresh. The refresh default is 120 s, so at most 30 calls an hour; the CI source makes about 1500 (13 repos x 120 refreshes, measured from its `repos` file and 30 s default): both stay far under 5000 an hour. A pull request in two lists is one row (the review one).
- Local repos: the lines of `tabrail-git/repos` (one path per line, `#` comments, `~` allowed) when that file exists, else every directory with a `.git` directly under `~/Dev` (depth 1, worktrees of the same repo skipped by their `.git` file). Per repo `GIT_OPTIONAL_LOCKS=0 git -C R status --porcelain=2 --branch` (no `fetch`, no `pull`, no network, a 3 s timeout, at most 8 at a time): `dirty` when any changed or untracked file, `ahead` when `branch.ab` says ahead and it is clean, `behind` when behind only, `diverged` when both; clean repos print nothing. since is the last commit's time (`git log -1 --format=%ct`), note `3 changed, 2 ahead`, url the absolute path.
- `stat` lines: `PRs` (hers open), `to review`, `dirty`, `ahead`, printed in that order, zero counts omitted.
- Proxy handling as `tabrail-ci/source` (read it: a local proxy by default, unchanged inside the Claude sandbox or with an empty `TABRAIL_GIT_PROXY`), credentials stay in `gh auth`; never a token in a file, argument or output. A `gh` that fails or times out (8 s) prints no `pr` or `stat` line for GitHub and exits non-zero only when nothing at all could be read, so local rows still show; the panel's stale rule covers a total failure.
- Files under 100 lines (split `source` and a `.jq` or awk file as `tabrail-ci/` does), its own test beside it with a stub `gh` first on PATH printing canned JSON (all synthetic: `repo-a`, `user-a`) and throwaway `git init` repos in a temp dir; the test never runs the real `gh`, `git` on a real checkout, or a network call. `tabrail-ci/seed`-style helpers are not needed.
- vmConfig is her live config: branch `lde/tabrail-git`, commit, push, `gh pr create`, `gh pr merge --merge`, then `git switch main && git pull --ff-only` there; end on main, never switch it back; `~/Dev/vmConfig/tabrail-groups.conf` is hers and uncommitted: never touch it. Short commit messages, no attribution lines.
- CHANGELOG.md in tabrail: the go-live line (`git -C ~/Dev/vmConfig pull --ff-only`, Ctrl+Space `r`) and a `Check:` bullet: `~/Dev/vmConfig/tabrail-git/source | head` shows her pull requests and repos before she opens the dashboard.

**Never:** `git fetch`, `git pull` or any network call by git; a `gh` call per repo; writing to a repo; a real name in the tabrail repo (the vmConfig repo may hold her paths, the public one never); a change to `tabrail-ci/`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Both lists | stub gh: 2 authored (one failing), 1 review-requested | 3 `pr` lines in the story-10 format, `stat PRs 2`, `stat to review 1` | N/A |
| Dirty repo | temp repo with an edited file | `repo` line, state `dirty`, note `1 changed` | N/A |
| Ahead | temp repo with an unpushed commit on a bare remote | state `ahead`, `1 ahead` | N/A |
| Clean | temp repo with nothing | no line | N/A |
| gh fails | stub exits 1 | local lines still print, exit 0 | exit 1 only if nothing was read |
| Fast | many repos | at most 8 `git` at a time, none fetching (a stub `git` logs its arguments) | N/A |
| Proxy | default / `TABRAIL_GIT_PROXY=` / sandbox | as tabrail-ci's source | N/A |

</frozen-after-approval>

## Code Map

- `~/Dev/vmConfig/tabrail-ci/` -- `source` (33 lines: repo list, proxy :11-14, parallel jobs :29, 8 s timeouts :21), `runs.jq`, `source-test` (72), `repos`, `seed`: the style and the test pattern to copy. `~/Dev/vmConfig/tmux.conf:65-66` sets `@tabrail_ci`: set `@tabrail_git` beside it.
- Story 10's line format and the panel's options; `src/ci/parse.rs` as the model of a parser.

## Tasks & Acceptance

**Execution:**
- [ ] `~/Dev/vmConfig/tabrail-git/source` (+ helper file), `source-test`, the `tmux.conf` line.
- [ ] tabrail: `CHANGELOG.md` go-live and `Check:` lines, README's source paragraph.

**Acceptance Criteria:**
- Given the stub gh and throwaway repos, then the source prints exactly the lines of the matrix, in the format story 10 parses (feed its output to the panel's own parser in a unit test or a test with the panel's fake path).
- Given a stub `git` that logs, then no `fetch`, `pull` or network argument appears.
- Given the real script run by Lynn, `tabrail-git/source | head` shows her pull requests and repos; with no network the panel shows `stale` and the local rows.

## Verification

**Commands:**
- `~/Dev/vmConfig/tabrail-git/source-test` -- expected: no FAIL; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf`.
