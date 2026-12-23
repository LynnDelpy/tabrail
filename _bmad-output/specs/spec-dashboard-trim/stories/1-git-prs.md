---
title: 'The git panel lists only what concerns Lynn'
type: 'feature'
created: '2026-12-23'
status: 'ready-for-dev'
baseline_commit: ''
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
- [ ] The config reader (a file of its own if `source` would pass 100 lines), the aliases, `prs.jq`, the checks, a line in vmConfig's README or the script header naming the config keys.
- [ ] In this repo: README and CHANGELOG lines and the `Check:` bullet (the git panel's source section), nothing else.

**Acceptance Criteria:**
- Given the stub `gh` records the query, then it holds `author:@me`, `user-review-requested:@me`, `assignee:@me`, one `team-review-requested:` per configured team and `created:>=` with the date 30 days (or `days`) before `TABRAIL_GIT_NOW`, on every search, and no bare `review-requested`.
- Given the matrix, then the rows, states and notes above; every `pr` line has the panel's eight fields.
- Given every file, then none is over 100 lines and none names a real org, team or repo.

## Verification

**Commands:**
- `tabrail-git/source-test` (and `-more`), `tabrail-ci/source-test`, `tabrail-backup/source-test` -- expected: no FAIL. Lynn's real check, once merged: `gh api search/issues -f q='is:pr is:open review-requested:@me' --jq .total_count` against the same with `user-review-requested:@me`, then `~/Dev/vmConfig/tabrail-git/source | grep -c '^pr'`; add `team=ORG/SLUG` (`gh api user/teams --jq '.[]|.organization.login+"/"+.slug'` lists hers) to `~/.config/tabrail/git`.
