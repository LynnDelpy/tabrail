# Release queue: workspace look, release 2026-12-28 (orchestrator to builder)

Stacked on release 2026-12-27 (`release-queue-2026-12-27.md`), which is stacked on 2026-12-26. Story branches `lde/look-<id>-<slug>` from `origin/lde/release-2026-12-28`, PR base that branch,
"part of #128" in the body. The orchestrator retargets each release PR to main as the one below it is merged.

## Order (ids are per spec, `spec-workspace-look`)

After spec-chat-gate (6 stories) and spec-tabrail-menu (3 stories) are merged, one story at a time on the orchestrator's word:

1. Story 1 (state classes and marks): `/bmad-build _bmad-output/specs/spec-workspace-look 1`. Merged (#143, 4c7af29).
2. Story 2 (the agents block): `/bmad-build _bmad-output/specs/spec-workspace-look 2`. Merged (#144, 097c9e8).
3. Story 3 (themes): `/bmad-build _bmad-output/specs/spec-workspace-look 3`. Merged (#145, 5ee8956).
4. Story 4 (notifications): `/bmad-build _bmad-output/specs/spec-workspace-look 4`. Merged (#146, 2f58210).
5. Story 5 (the per-chat done switch in the chat menus): `/bmad-build _bmad-output/specs/spec-workspace-look 5`. Merged (#147, 4db14a9).

## Rules

Those of `release-queue-2026-12-26.md`. The look reads the state machine and never changes it. Every new feature off: the sidebar draws byte for byte as before.
