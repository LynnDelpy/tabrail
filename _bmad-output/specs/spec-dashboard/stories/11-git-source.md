---
title: 'The default git source in vmConfig'
type: 'feature'
created: '2026-12-18'
status: 'done'
baseline_commit: '9f2dee95617a03d0d4a50365f6df1a4d35e0d820'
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
- [x] `~/Dev/vmConfig/tabrail-git/source` (+ helper file), `source-test`, the `tmux.conf` line.
- [x] tabrail: `CHANGELOG.md` go-live and `Check:` lines, README's source paragraph.

**Acceptance Criteria:**
- Given the stub gh and throwaway repos, then the source prints exactly the lines of the matrix, in the format story 10 parses (feed its output to the panel's own parser in a unit test or a test with the panel's fake path).
- Given a stub `git` that logs, then no `fetch`, `pull` or network argument appears.
- Given the real script run by Lynn, `tabrail-git/source | head` shows her pull requests and repos; with no network the panel shows `stale` and the local rows.

## Verification

**Commands:**
- `~/Dev/vmConfig/tabrail-git/source-test` and `~/Dev/vmConfig/tabrail-git/repo-test` (the folders' side), one at a time, and `cargo test` (the parser test of the source's output) -- expected: no FAIL; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf`.

## Implementation Notes

- **Process:** the vmConfig part was drafted in a scratch worktree of vmConfig (the live checkout never left main) while story 10's review held every tmux test; two read-only reviewers (blind, verification-gap) on it, eight automated security reviews (the plugin's, on each commit and push), then merged as vmConfig PRs #57 (the source), #58 (blanking filter drivers), #59 (its revert), #60, #61 and #62 (the filter check: fail closed, byte locale, the merged config with its scopes); the tabrail part (this PR) is the CHANGELOG go-live and `Check:` lines, the README paragraph and one parser test.
- **vmConfig files** (`tabrail-git/`): `source` (51 lines: proxy as `tabrail-ci/source`, one `gh api graphql` call in the background, the folders eight at a time, the `stat` counts, the exit rule), `prs.jq` (the answer as `pr` lines, a title cleaned of every control character, the review row for a pull request in both lists), `repo` (one folder: `git status --porcelain=2 --branch`, `log -1` for the time), `source-test` (25 checks: a stub gh) and `repo-test` (21: throwaway repos, a stub git that logs and measures), `tmux.conf` line 70. No `repos` file is shipped: the scan of `~/Dev` is the default and `repos` is the trusted list.
- **Contract with story 10:** ids are `owner/repo#N` and the folder's path, so a pull request and a repo never share one; a `stat` line has an id (its label) and six fields; `since` is the creation or last-commit epoch. `src/git/rows/tests.rs` parses the source's own output (captured with the stub gh and two throwaway repos) to five rows in order and the title `2 PRs · 1 to review · 1 dirty · 1 ahead`.
- **`@me`:** accepted by the GraphQL search: the spec session ran the real source once against the real gh (read-only, counts only) and her own and her review-requested pull requests came back. Nothing in a build or test contacts GitHub. The story's fallback (the login read once, cached in `$XDG_CACHE_HOME`) is not needed and not built; `TABRAIL_GIT_ME=login` in front of the command in `@tabrail_git` stays as the escape.
- **The matrix and the acceptance text differed:** the matrix (frozen) says a failing gh leaves the folders printing with exit 0; the acceptance sentence says "with no network the panel shows `stale` and the local rows". The spec session decided the acceptance sentence wins (an exit 0 on a down tunnel would silently erase the pull requests and `to review`, a false "nothing waits for you"): vmConfig #63. A gh with no answer (fail, timeout, no data) prints the folders' `repo` lines, no `stat` line and exits 1, so the panel keeps its pull request rows and counts (`Table::update` with `whole` false) and says stale (the Down note on a first run); a partial answer (data with errors) lists what came, exit 0. The frozen matrix row "gh fails" still reads the old way.
- **Trust:** git runs a folder's own configuration for a status. `repo` switches off `core.fsmonitor`, `log.showSignature`'s `gpg.program`, lazy fetches (`GIT_NO_LAZY_FETCH`) and every transport (`GIT_ALLOW_PROTOCOL=none`), and lets status leave submodules alone (`--ignore-submodules=dirty`: a submodule's own changes do not count). A folder the scan finds is skipped (a line on stderr, exit 1) when its config, includes followed, names a filter's `clean` or `process` command or an `lfs.extension`, or when that read fails or takes over 3 s; a folder listed in `repos` is trusted. Blanking or allow-listing the drivers was built (#58) and reverted (#59): includes, a value with a newline, `=` in a name, `lfs.extension.*` and a submodule's config got around it, and git-crypt and local git-lfs folders showed every file as changed. Not claimed: that no other config key makes git run something for a status.
- **Public repo:** the parser test and the README use `user-a`, `repo-a`, `/home/test/dev`, `ci.example`; vmConfig is hers and holds the scripts.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a pull request in both lists kept the "mine" row, the test locked it in (gap: high) | high | patch | the review row wins as the story says (`prs.jq`), asserted with the counts |
| the query text was asserted by substrings: `first: 500`, `commits(first: 1)`, a swapped alias survived (gap: high) | high | patch | the whole query to the letter, five mutations fail |
| "git only read" looked at the log of another run (gap: high) | high | patch | the check runs on the dev run's log; a fetch only for ahead repos is caught |
| one gh call, never one per folder, was asserted with no folder (gap) | medium | patch | the stub logs its calls: one for nine folders and for a run with a folder |
| the worktree and plain-folder skips could not fail (gap) | medium | patch | a dirty worktree, and neither is ever given to git |
| the exit branch "gh fails, folders exist, none readable"; no git on PATH (gap) | medium | patch | both exit 1 and 127 |
| the story's Verification command ran half the tests (gap) | medium | patch | both test files named |
| AC1: nothing fed the source's output to the panel's parser (gap) | medium | patch | the Rust test above |
| comments in `repos`, the `~/Dev` default, the 3 s and 8 s defaults, the stat order, three more state orders, the credentials in gh's arguments, `TABRAIL_GIT_PROXY=URL`, lowercase `no_proxy`, the `tmux.conf` line, `since` the last commit (gap) | low | patch | a check each |
| the last line of `repos` with no newline was dropped; `~user` became `$HOMEuser`; a trailing slash gave an empty name (blind) | medium | patch | `|| [[ -n $f ]]`, only `~` and `~/` expand, `${1%/}` |
| a title's control characters; `@tsv` doubled a backslash; the folders' output order (blind) | medium | patch | `\p{Cc}` out, `join`, zero-padded names |
| gh answering data with errors (exit 1) lost every pull request (blind) | medium | patch | `.data != null` decides; `partial answer` on stderr |
| `timeout` leaves its own group: a TERM left gh and git running; the test could not see it (blind) | medium | patch | `timeout --foreground`; the TERM check looks for a random token and fails without it |
| `core.fsmonitor`, a `gpg.program` with `log.showSignature`, a promisor remote's lazy fetch run commands or the network for a status (security) | medium | patch | switched off, a control shows plain git runs each of the three; mutations fail |
| the folder's own filter drivers (security, five rounds) | medium | patch, revert, patch | #58 blanked them: holes and false "changed" rows (#59 reverted); #60 to #62 skip scanned folders that name one (the merged config with its scopes is read: an include, a conditional include whose condition sits in another scope, an `lfs.extension`, a read that fails, hangs or has a name that is no UTF-8 all skip; your global filters stay), `repos` trusts |
| a submodule's own config (security) | medium | patch | `--ignore-submodules=dirty` |
| `@me` in a GraphQL search was unverified (gap) | low | settled | the spec session ran the real source once: accepted; no login cache needed |
| the acceptance text says `stale`, the matrix a vanished pull request row (gap) | medium | patch | the acceptance sentence wins (the spec session): a gh with no answer prints the folders, no counts, exit 1; vmConfig #63; `rows/tests.rs` asserts the panel keeps the pull requests and the counts |
| no edge-case reviewer ran on the tabrail diff (a Rust test and docs) | low | document | the blind and gap reviews were of the implementation, in vmConfig |

