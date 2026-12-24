---
title: 'The backup source prints the problems as item rows'
type: 'feature'
created: '2026-12-23'
status: 'in-progress'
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
- [ ] `report.jq`, the checks, README and CHANGELOG lines in this repo.

**Acceptance Criteria:**
- Given the matrix, then the output is the summary rows, the `item` rows and the counts; no problem is a `backup` row besides the summaries.
- Given every file, then none is over 100 lines and none names a real context, namespace or collection.

## Verification

**Commands:**
- `tabrail-backup/source-test`, `tabrail-ci/source-test`, `tabrail-git/source-test` -- expected: no FAIL. Lynn's real check after the merge: `~/Dev/vmConfig/tabrail-backup/source | column -t -s $'\t'` shows `item` lines, and the panel's list only the summaries.
