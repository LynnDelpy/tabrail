# Release queue: workspace look, release 2026-12-30 (orchestrator to builder)

Not stacked: release 2026-12-26, 2026-12-27 and 2026-12-28 are in main. Story branches `lde/look-<id>-<slug>` from `origin/lde/release-2026-12-30`, PR base that branch,
"part of #128" in the body. Lynn merges the release PR into main.

## Order (ids are per spec, `spec-workspace-look`)

One story at a time on the orchestrator's word. Story 6 ships alone first: it is the fix Lynn asked for on 2026-12-29 (she does not want the agents block).

1. Story 6 (remove the agents block): `/bmad-build _bmad-output/specs/spec-workspace-look 6`. Merged (#149, cf768b3).
2. Story 7 (the needs-you mark on folded groups and scroll markers): `/bmad-build _bmad-output/specs/spec-workspace-look 7`. Merged (#150, 9d95590). Droppable on Lynn's word.

## Rules

Those of `release-queue-2026-12-26.md`. The sidebar draws the lines of release 2026-12-24 again; the state machine is never changed.
