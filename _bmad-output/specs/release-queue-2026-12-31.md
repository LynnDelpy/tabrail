# Release queue: Ctrl+Space menu, release 2026-12-31 (orchestrator to builder)

Releases to 2026-12-30 are in main (e2f4aee). One story branch `lde/menu-4-like-before` from `origin/lde/release-2026-12-31`, PR base that branch, "part of #128" in the
body. Lynn merges the release PR into main.

## Order (ids are per spec, `spec-tabrail-menu`)

1. Story 4 (the menu like before): `/bmad-build _bmad-output/specs/spec-tabrail-menu 4`. The fix for Lynn's complaint of 2026-12-31. Merged: #152 (head abb12e3).

## Rules

Those of `release-queue-2026-12-26.md`. No change under `src/`, so no perf run. vmConfig needs no change: its Tools file and binding stay.
