---
title: 'The backup source prints the problems as item rows'
type: 'feature'
created: '2026-12-23'
status: 'done'
baseline_commit: '4a8a7d1cfd9abe68c6f63f1bd0a13e89452fb0f6'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-backup-panel/stories/2-backup-source.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `tabrail-backup/source` prints a summary row per environment and kind and, mixed in as more `backup` rows, one for each failed or late item (SPEC CAP-4). With story 4's panel the items belong behind Enter.

**Approach:** `report.jq` prints the item rows (failed, late, and now running) as `item` rows: `item`, id `ENV-KIND-NAME` (as now), name, `ref` the id of their summary row (`ENV-KIND`), state, `since` (the time shown, as now), url empty, note why. The summary rows and `stat` lines do not change, and a kind that did not answer is still one summary row with no item. An ok item is only counted. The summary's note keeps the counts (`2 late, 1 failed`).

## Boundaries & Constraints

**Always:**
- vmConfig only (`tabrail-backup/`, `lde/` branch, PR, wait for the spec chat's review before `gh pr merge --merge`, end on main, her `tabrail-groups.conf` never touched), after story 4 is merged and live on her checkout (an older panel skips `item`, so the problems would vanish from the list until it is).
- Files under 100 lines; stubs only (`kubectl-stub`, `source-canned`), synthetic names; `source-test`'s `bad` parser learns `item` (six or more fields, a state of the four, a number of seconds) and a check that every item's `ref` is a summary row's id and every id is unique within its kind.
- This repo: README and CHANGELOG lines and a `Check:` bullet only.

**Never:** a call to a cluster, Grafana or any service from a test; changing what counts as failed or late.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Problems | the stub answers of backup story 2's matrix | the same summary rows and counts; the three problem items as `item` rows under their summaries' ids | N/A |
| All fine | all ok | six summary rows, no item | N/A |
| Running | a Solr collection in progress, nothing worse | its summary `running` and one `item` row `running` | N/A |
| No answer | one kind's call fails | one summary `failed` `no answer`, no item | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-backup/report.jq` (the item rows), `source-test` and `source-test-more` (the `bad` parser, the matrix checks), no change to `source`, `source-lib` or the `.jq` kind files unless the ids need it.

## Tasks & Acceptance

**Execution:**
- [x] `report.jq`, the checks, README and CHANGELOG lines in this repo.

**Acceptance Criteria:**
- Given the matrix, then the output is the summary rows, the `item` rows and the counts; no problem is a `backup` row besides the summaries.
- Given every file, then none is over 100 lines and none names a real context, namespace or collection.

## Verification

**Commands:**
- `tabrail-backup/source-test`, `tabrail-ci/source-test`, `tabrail-git/source-test` -- expected: no FAIL. Lynn's real check after the merge: `~/Dev/vmConfig/tabrail-backup/source | column -t -s $'\t'` shows `item` lines, and the panel's list only the summaries.

## Implementation Notes

- **Two repos.** vmConfig (`tabrail-backup/`, branch `lde/backup-items` from `origin/main` a9baf24, built in a scratch worktree, her checkout and her uncommitted groups file never touched): `report.jq` (the summary id is bound once, `$id`, and is the summary row's id and every item's `ref`; the item rows are `item`, `ENV-KIND-NAME`, name, `$id`, state, the time shown, no URL, the note; failed, late and running items), `source`'s header comment (the only change there), `source-test` and `source-test-more`. This repo, branch `lde/trim-5-backup-items` from the release tip 4a8a7d1: README, CHANGELOG with the `Check:` bullet, this file; no code.
- **The tests.** `bad`, the panel's parser applied by hand, learns `item`: six or more fields, a state of the four, seconds, an id unique within its kind, the `ref` a `backup` row's id that the item's own id starts with. `fld` and `ids` read the summaries only, `ifld` and `itn` the items, so a problem printed as a `backup` row fails. Every assertion about an `ENV-KIND-NAME` id moved to `ifld` or `itn` (a check that an item is absent is `itn` with a positive sibling, never `-z` of a field). The problems check is two: the six summaries as the only `backup` rows, and the four items with their refs, times and notes (the matrix says three problems, one of each kind; the scenario has a second `/data` path since story 2 of the backup panel, and all four are asserted). New: the same item in both environments (two refs, no id twice), a kind with a problem whose one call fails (no answer, no item), no item in the all-fine and no-answer loop, a running item with its time. Run against the old `report.jq`, the four checks about items fail (red), against the new one all pass (green); no mutation runs of my own.
- **Read the spec one way (deviations):** (1) a failed or late item whose backup also runs says `in progress` after its why (`no success for 100 h, in progress`): the story names `running` items, and what a person looking at the page wants to know is whether someone is on it; the state is still the worst one, the summaries and counts are unchanged; one line in `report.jq` to revert; (2) the note of an item that only runs is `in progress` (the story says "note why" and Solr gives none); (3) an item's time is `at`, the last success, a running one's too (the story: "the time shown, as now"; the Solr gauge has no start), so the page shows `running 4h` for a backup that last succeeded four hours ago, as the summary does; (4) the panel's hint reads `Enter: the 1 problem` for a backup that only runs: the spec calls a run in progress a problem (SPEC: "Only problems are items (failed, late, running)"); (5) `source`'s header, a comment, is changed although the Code Map says the file stays: it said the problems were `backup` rows.
- **Limits:** an item id is `ENV-KIND-NAME` as before: two environments named so that the joined text of one equals another's (`a-k8up` and `a`) would repeat an id and the panel would keep the first; the names are hers and the scheme is the old one. A kind whose summary does not print (no series) prints no item either.
- **Go-live order** (CHANGELOG): the panel of story 4 built and restarted first, vmConfig pulled after; the source is inert until `@tabrail_backup` names it, so nothing needs undoing. The vmConfig PR is the spec chat's to merge, after story 4 is live on the checkout the panel runs from.
- **Verification:** vmConfig, from the worktree: `tabrail-backup/source-test` 38 checks (35 before), `tabrail-ci/source-test` 24, `tabrail-git/source-test` 25, no FAIL, her groups hash `d42e44bd9c47` unchanged; no file of `tabrail-backup/` is 100 lines. Scrub of both diffs against her real names and the usual words: no hit. Not run: `source` itself (it would call her clusters: the `Check:` bullet is hers), the panel's tests (no panel code changed; story 4's `-page` test pins the page), mutation runs.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round, over both diffs.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a failed or late item that also runs hides the run (blind, edge) | low | patch | `in progress` is appended whenever `.run`; the four-state check expects it |
| the CHANGELOG Check used a bare `source` (the shell builtin) and ran the real source twice (blind) | medium | patch | the full path, one run into a file read twice |
| the Check overstated the counts (`backup` six, `stat` one per state) (blind, edge, gap) | low | patch | "at most six", `stat` for the states that have items |
| the Check tested only the shape of `ref`, not that it names a summary (blind) | low | patch | a join of the items' refs with the `backup` ids |
| the go-live note had no probe and no undo (blind) | low | patch | the story 4 Check is the probe; the source is inert until `@tabrail_backup` names it, so nothing to undo |
| `bad` accepted an item whose `ref` is another environment's summary (blind, edge) | low | patch | the item's id must start with its `ref` and a dash |
| no item case in the second environment (blind, edge) | medium | patch | the same item in both environments, refs `prod-cnpg` and `test-cnpg` |
| absence checks `-z $(ifld ...)` pass for a misspelt id; the `-z` pair was vacuous (blind, edge) | low | patch | `itn` of the id is 0 beside `itn` of a sibling that is 1; a present item's URL is empty beside a positive field |
| the problems check chained 25 conditions in one `check` (blind) | low | patch | two checks, summaries and items |
| a running item's time was unpinned (gap) | low | patch | `ifld prod-solr-ns-d/coll-a 6` is `ago 4` |
| a running item's `since` is the last success, the panel docs say a running row's is its start (blind, edge, gap) | low | dismiss | the story: "the time shown, as now"; Solr has no start; documented in `report.jq`, README and the notes above; for the spec chat |
| a running-only backup reads `Enter: the 1 problem`, the docs call an item a problem (blind, edge, gap) | low | dismiss | the spec's own word (running is a problem there); README now says an item is failed, late or a run in progress; a question for the spec chat |
| ids of hyphenated environment names can collide (edge) | low | dismiss | contrived (an environment `a-k8up` beside `a`), the id scheme is the old one; noted in the limits |
| the README sentence on the source's rows was hard to read (blind) | low | patch | split into two sentences |
| story bookkeeping: the vmConfig base and the PRs, the task, the notes (blind) | low | patch | this file |
| the summary's note order is failed, late, running, the spec's example reads `2 late, 1 failed` (edge) | low | dismiss | unchanged by this story; the spec's example is an example |
