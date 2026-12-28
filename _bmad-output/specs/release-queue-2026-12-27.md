# Release queue: tabrail menu, release 2026-12-27 (orchestrator to builder)

Same model as release 2026-12-26 (`release-queue-2026-12-26.md`), stacked on it: this branch starts from `lde/release-2026-12-26`; when that release PR is merged the orchestrator
retargets this one to main. Story branches `lde/menu-<id>-<slug>` from `origin/lde/release-2026-12-27`, PR base that branch, "part of #128" in the body.

## Order (ids are per spec, `spec-tabrail-menu`)

1. Story 1 (the generator, sections, Tools file): `/bmad-build _bmad-output/specs/spec-tabrail-menu 1` after the six stories of spec-chat-gate are merged (release 2026-12-26 is one story at a time, and this spec reads its settings page and values). Merged (#139, e49ec0d).
2. Story 2 (the keys page): `/bmad-build _bmad-output/specs/spec-tabrail-menu 2`. Merged (#140, 6da57fa).
3. Story 3 (the chat section): `/bmad-build _bmad-output/specs/spec-tabrail-menu 3`. Merged (#141, 5578a33).
4. Gate story 7 (parser gaps, spec-chat-gate: an unreadable cd, a free-text option value, a function body), after 3: `/bmad-build _bmad-output/specs/spec-chat-gate 7`. Written 2026-12-27 from the three notes of the automated security review of #139; it changes code that release 2026-12-26 (PR #130) brings, so it starts only when #130 is in main or this branch has it (it has: this branch started from it). Merged (#142, 66a4a85).

One story at a time, one PR open; the orchestrator says when the next starts.

## Rules

Those of `release-queue-2026-12-26.md`. Nothing edits her `tmux-menu.conf`: the binding is a vmConfig PR at go-live.

## Readings of the spec chat (2026-12-27, after the gate release was merged; not frozen text)

- The tree this branch starts from has all six gate stories (release 2026-12-26, PR #130 ready for Lynn): the menu reads `tabrail-gate value|set|review|review --label`, `tabrail-gate-pick`'s lookup of the chat (`Tab::chat` rule), `@gate_wait` and the settings file as they are built there (README "Chat gate"), not as the gate spec planned them. The chat's values are blocked, once, allowed and default (`set KIND unset`); a merge's mark says `Review` with no count.
- Keys the page of story 2 must list that the gate release added: Alt+i (settings page), Alt+r (the chat's chooser, nine choices with Review), `r` on an agents row (a pane key, not looked up), right-click menu entries (not keys).
- A test that runs a program of hers through a popup puts a fake first on the server's PATH and stops unless the server finds the fake (`test/tabrail-gate-test-review` does); lazygit sits in `/usr/bin` on her machine.
- A pin must be shown to fail on the broken code (the spec chat's mutants found a pin that could never fail: a `checkp` condition reading `$bad` read checkp's own local; fixed, the lib's locals are `cp_label` and `cp_bad`). Run the story's own mutants of its pins before the PR, as the spec chat will.
- Sidebar code that is only reached for a Claude tab needs the spec chat's `CLAUDES=10 GATEWAIT=1 test/tabrail-perf-test 75` ABBA beside the plain one (`DASH=1 test/tabrail-perf-test 5 75`); `tabrail-menu` itself runs only when the menu opens, so a story that touches nothing in `src/` needs neither.
- Go live of this release is a vmConfig PR for `tmux-menu.conf` after tabrail is pulled, which the spec chat opens and Lynn merges; nothing here edits her file.
