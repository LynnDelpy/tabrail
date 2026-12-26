# Release queue: tabrail menu, release 2026-12-27 (orchestrator to builder)

Same model as release 2026-12-26 (`release-queue-2026-12-26.md`), stacked on it: this branch starts from `lde/release-2026-12-26`; when that release PR is merged the orchestrator
retargets this one to main. Story branches `lde/menu-<id>-<slug>` from `origin/lde/release-2026-12-27`, PR base that branch, "part of #128" in the body.

## Order (ids are per spec, `spec-tabrail-menu`)

1. Story 1 (the generator, sections, Tools file): `/bmad-build _bmad-output/specs/spec-tabrail-menu 1` after the six stories of spec-chat-gate are merged (release 2026-12-26 is one story at a time, and this spec reads its settings page and values).
2. Story 2 (the keys page): `/bmad-build _bmad-output/specs/spec-tabrail-menu 2`.
3. Story 3 (the chat section): `/bmad-build _bmad-output/specs/spec-tabrail-menu 3`.

One story at a time, one PR open; the orchestrator says when the next starts.

## Rules

Those of `release-queue-2026-12-26.md`. Nothing edits her `tmux-menu.conf`: the binding is a vmConfig PR at go-live.
