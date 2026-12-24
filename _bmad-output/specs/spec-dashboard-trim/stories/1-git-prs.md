---
title: 'The git panel lists only what concerns Lynn'
type: 'feature'
created: '2026-12-23'
status: 'done'
baseline_commit: '40bc8b9'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/stories/11-git-source.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `tabrail-git/source` lists every PR Lynn authored and every PR with `review-requested:@me`, which also matches the teams she belongs to, with no age limit: far too many rows (SPEC CAP-1).

**Approach:** In `~/Dev/vmConfig/tabrail-git/source` the one `gh api graphql` call gets these searches (aliases), each `is:pr is:open archived:false created:>=DATE`, DATE the day `days` back: `author:@me` (mine, as now), `user-review-requested:@me` and `assignee:@me` (asked of her personally), and one `team-review-requested:ORG/SLUG` per team in her config. Never the plain `review-requested`. Mine keep their states (failing, changes, approved, pending, draft, open); every other row has state `review` and a note: `asks you`, `assigned to you` or `asks ORG/SLUG`. One PR in several lists is one row (the review row wins, as now). `prs.jq` learns the aliases; the `repo` and `stat` lines and the failure rules (a gh with no answer: lines and `stat` left out, exit 1) do not change.

## Boundaries & Constraints

**Always:**
- vmConfig only (`tabrail-git/`, `lde/` branch, PR, wait for the spec chat's review before `gh pr merge --merge`, end on main, her `tabrail-groups.conf` never touched); files under 100 lines (`source` is 52, `source-test` 86: put new checks in a sibling `source-test-more`, as `tabrail-backup/` does).
- **Config** `~/.config/tabrail/git` (`TABRAIL_GIT_CONFIG` moves it for a test), `key=value` lines, no secret: `days=30` (1 to 365, else 30), `team=ORG/SLUG` (zero or more, up to 5, each matching `^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$`, else ignored and said once on stderr). No file: 30 days, no team search. `TABRAIL_GIT_NOW` moves the clock for a test.
- The date is computed by the script, `date -u -d "@$((now - days * 86400))" +%F`.
- The qualifiers are GitHub's (docs.github.com, "Searching issues and pull requests"): `user-review-requested:@me`, `team-review-requested:ORG/TEAM`, `assignee:@me`, `created:>=YYYY-MM-DD`. Whether the GraphQL `search` field takes them exactly like the web search is not in the docs: Lynn's real run compares counts (below).
- The repo is public but vmConfig is private; still no real org, team or repo name in a test, fixture or PR text of tabrail: synthetic (`org-a/team-a`).

**Never:** a call to GitHub or any company service from a build or a test (the stub `gh` only); a credential in an argument, a fixture or an output; changing the panel (`src/git*`) or the `repo` lines.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| No config | no file | queries with `created:>=` 30 days back, no team alias, rows as before for what comes | N/A |
| Team | `team=org-a/team-a` | a `team-review-requested:org-a/team-a` search; its PRs are `review` rows with note `asks org-a/team-a` | N/A |
| Two lists | the same PR as asked of her and of the team | one row, note `asks you` | N/A |
| Mine and asked | her own PR also in a review list | one row, `review` | N/A |
| Days | `days=7`, `days=0`, `days=x`, `days=400` | 7; 30 for the other three | a bad value is ignored |
| Bad team | `team=a b`, `team=/x`, a sixth team | ignored, one stderr line | N/A |
| gh fails | no answer | as now: `pr` lines and `stat` out, folders still print, exit 1 | as now |

</frozen-after-approval>

## Code Map

- `tabrail-git/source` (query `Q`, the `gh api graphql` call, its fragment), `tabrail-git/prs.jq` (`prs($k)`, `state`, `line`), `tabrail-git/source-test` (the stub `gh`'s canned answer: it must learn the new aliases), `tabrail-git/repo` untouched.

## Tasks & Acceptance

**Execution:**
- [x] The config reader (a file of its own if `source` would pass 100 lines), the aliases, `prs.jq`, the checks, a line in vmConfig's README or the script header naming the config keys.
- [x] In this repo: README and CHANGELOG lines and the `Check:` bullet (the git panel's source section), nothing else.

**Acceptance Criteria:**
- Given the stub `gh` records the query, then it holds `author:@me`, `user-review-requested:@me`, `assignee:@me`, one `team-review-requested:` per configured team and `created:>=` with the date 30 days (or `days`) before `TABRAIL_GIT_NOW`, on every search, and no bare `review-requested`.
- Given the matrix, then the rows, states and notes above; every `pr` line has the panel's eight fields.
- Given every file, then none is over 100 lines and none names a real org, team or repo.

## Verification

**Commands:**
- `tabrail-git/source-test` (and `-more`), `tabrail-ci/source-test`, `tabrail-backup/source-test` -- expected: no FAIL. Lynn's real check, once merged: `withproxy gh api -X GET search/issues -f q='is:pr is:open review-requested:@me' --jq .total_count` against the same with `user-review-requested:@me`, then `~/Dev/vmConfig/tabrail-git/source | grep -c '^pr'`; add `team=ORG/SLUG` (`gh api user/teams --jq '.[]|.organization.login+"/"+.slug'` lists hers) to `~/.config/tabrail/git`.

## Implementation Notes

- **The change (vmConfig PR #75 at b5a45c0, merged 2026-12-24 after her count probe, vmConfig main 84674f5, base a9baf24; this repo's baseline 40bc8b9):** `tabrail-git/source-lib` (new: the config reader and `searches`, which builds the query, gh's `-f` arguments and the team list), `prs.jq` (the new aliases and the notes), `source` (calls `searches`, hands the teams to `prs.jq`), `source-test` (the checks that named `mine` and `rev` rewritten in place), `source-test-more` (new, sourced at the end of `source-test`), `repo-test` (copies `source-lib`: one word). Here: README and CHANGELOG (the git panel's source section, a `2026-12-24 (in progress)` heading with the release's intro line, a `Check:` bullet). `src/git*` and the `repo` lines are untouched.
- **The searches:** one alias each, `mine` (`author`), `you` (`user-review-requested`), `assigned` (`assignee`) and `team0` to `team4` (`team-review-requested`), all `is:pr is:open archived:false created:>=DATE`, and the three that are not `mine` also `-author:ME` (GitHub's exclusion syntax, so her own pull requests are only in `mine`; whether the GraphQL search takes it is for the first real run, said in the README and the `Check:` bullet), DATE `date -u -d "@(now - days*86400)" +%F` (a UTC day, so the window is 30 or 31 days). The variables are declared only for the aliases that exist, and the team names are only ever the *values* of `-f teamN=...`, never part of the query text. `TABRAIL_GIT_ME` replaces `@me` in all three personal searches. Never the plain `review-requested`.
- **Qualifiers (docs.github.com/en/search-github/searching-on-github/searching-issues-and-pull-requests, read by `recherche` from a summarising fetch, not verbatim):** `user-review-requested:@me` is documented ("directly been asked to review"), `team-review-requested` has an example in the ORG/TEAM form, `review-requested` is documented as including a user's teams (why it is never used). `assignee:@me` is not shown as such (`assignee:USERNAME` and the rule that `@me` replaces a username are) and `created:>=` is not shown for `created` (the range syntax is general). The GraphQL `search` reference (docs.github.com/en/graphql/reference/search) says "GitHub search syntax is supported" and does not mention `@me`; the current source already sent `author:@me` and `review-requested:@me` through it. The count comparison (the `Check:` bullet) is the one proof.
- **Read the spec one way:** (1) precedence of the notes: `asks you`, then `assigned to you`, then the teams in the config's order (the matrix fixes only a request to her over a team's); a PR in two team lists has the first one's note. (2) The matrix row "Mine and asked" (her own PR also in a review list: one `review` row) is **unreachable for those lists by decision of the spec chat after the review**: the `you`, `assigned` and team searches carry `-author:ME`, and `prs.jq` lets one of hers win if it comes in another list anyway, so a pull request of hers keeps its failing/changes/approved/pending state and counts under `PRs` (one she assigned to herself, or a team owns by a code-owners rule, included). (3) The reader is lenient (a BOM, CRLF, blanks around `=`, keys in any case, no final newline, `days=08` as 8), a repeated team (in any case) is ignored like a bad one, said once.
- **A bug found on the way, fixed here:** `clean` in `prs.jq` wrote `\\u2028` inside a jq string, which hands the regex the text `\u2028`; the regex engine reads that as the letters `u`, `2`, `0`, `8`, `9`, so every title lost them and the two real line separators passed. It now uses jq's own `\u2028` and `\u2029`, with a check (a title with those letters, digits and both separators).
- **Limits:** each search takes at most 50 (a longer list is cut in GitHub's order, said in the README); GitHub may answer a team it cannot search with an error that nulls the whole `data` (its `search` field is non-null; not verified), and then the panel keeps its rows and says `stale` until the config is fixed: decided with the spec chat, no retry without the teams (the README says so, and that the first run shows it); `-author:` in a GraphQL search is as unverified as the other qualifiers and fails the whole call the same way if it is not taken; the default 8 s now covers up to eight searches in one call, unchanged for want of evidence and named in the README as the first suspect if the first start says `no rows yet`, so the first real run shows whether it is enough (a timeout leaves the rows and says `stale`, at first start `no rows yet`); the note (field 8) is drawn after the title, so a narrow panel cuts it first and Enter shows only the URL (the panel is untouched by contract); `to review` counts every row that is not hers; an assignee stays assigned after she has reviewed, so such a row stays for the 30 days; her own pull requests older than `days` drop out. The panel runs the source with stderr to null, so the one line about a bad team is seen only by running the source by hand. `tmux.conf`'s comment ("the ones to review") is left as it is.
- **Verification:** `tabrail-git/source-test` 41 checks (with `-more`), `repo-test` 21, `tabrail-ci/source-test` 24, `tabrail-backup/source-test` 35, no FAIL, her groups hash `d42e44bd9c47` unchanged around each, no file over 100 lines (checked by the test too), a stub `gh` first on PATH that answers a canned file and logs what it was given (never GitHub), a scrub of every added line of both repos and both PR texts against the owners and repo names read locally from `tabrail-ci/repos` and the remotes of `~/Dev/*` (never `gh`, never its token file) and her real context names: none, and the usual words: none. Not run: the source against GitHub (hers is the count comparison), and mutation runs of my own.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round, on the files of `tabrail-git/` and the docs diff.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `clean` replaced `u`, `0`, `2`, `8`, `9` in every title and passed U+2028 (blind: high, pre-existing) | high | patch | verified with `jq -n`; the regex gets the characters; a check |
| `repo-test` copied no `source-lib` and failed 5 checks (blind: high) | high | patch | it copies it; run with the other three |
| a leading-dash team passed the regex and broke `jq --args`, so every row stayed stale (blind, edge: low) | low | patch | `--args --`; a check |
| `TABRAIL_GIT_NOW=08` aborted, a long one wrapped (blind, edge: low) | low | patch | decimal, 11 digits at most, else the real clock; a check |
| keys were case-sensitive, a repeat in another case took a slot (edge, blind: low) | low | patch | keys lower-cased, repeats compared lower-cased; a check |
| the bad-team check passed with a wrong regex; two teams, the multi-team query, days with teams, the UTC date, eight fields with notes, a repeated `days=`, comments were not pinned (gap: medium) | medium | patch | each is a check now |
| the `Check:` bullet used `gh api search/issues -f` (a POST), no proxy, compared counts of different filters, had no command for "none older than 30 days" (gap: medium) | medium | patch | `-X GET`, `withproxy`, the same filters in the web query, an `awk` for the asked rows and for the age |
| the README left out the 50 per search, the failing team and `source-test-more` (gap: low) | low | patch | said |
| an own pull request that is assigned to her or asks a team loses its state (edge, blind: medium) | medium | patch (decided by the spec chat) | `-author:` on the three asked searches, and `prs.jq` lets mine win; the matrix row is unreachable for those lists; the searches and the rows are checks |
| a team gh cannot search may fail the whole call (blind, edge: medium, unverified) | medium | document (decided by the spec chat) | no retry without the teams; README and notes say the panel stays `stale` until the config is fixed and the first run shows it |
| the 8 s timeout for up to eight searches (edge: medium) | medium | document | unchanged for want of evidence; the README names it as the first suspect for `no rows yet`; the first real run shows |
| the note is cut first in a narrow panel (edge: medium) | medium | document | the panel is untouched by contract |
| `to review` counts assigned and team rows, an assignee stays for the 30 days (edge: low) | low | document | the spec's rule |
| a trailing comment on a config line, an unreadable or a directory config are ignored silently (edge, blind: low) | low | document | notes |
| `tmux.conf`'s comment still says "the ones to review" (gap: low) | low | reject | outside the story's files |
| no check names a real org, team or repo (gap: low) | low | document | the scrub of every added line is the evidence, in the notes |
| the old stub `gh` exited 1 whenever `partial` was absent, so every earlier run took the partial-answer path unseen (found while checking the stderr of a run) | low | patch | the stub ends with `exit 0`; the partial check still sets `partial` |
| `source-lib` exists though `source` would have stayed under 100 lines; `source-test` grew from 86 to 90 lines (rewrites in place and the line that sources `-more`) | low | document | deviations from the story's text, as the reader and the checks need the room |
