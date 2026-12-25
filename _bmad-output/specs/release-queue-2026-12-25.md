# Release queue: sidebar scroll, release 2026-12-25 (orchestrator to builder)

Same model as release 2026-12-24 (`release-queue-2026-12-24.md`): the orchestrator (the spec chat) owns SPEC.md, stories.yaml, .memlog.md and this file; the
builder (Lynn's chat in `~/Dev/tabrail-build`) builds one story per PR into the release branch, started only after the orchestrator says the previous PR is merged.
Lynn merges the release PR into main; nobody else pushes to main. Never edit, build, test or git in `~/Dev/tabrail`.

## Branches

- Release branch `lde/release-2026-12-25`, stacked on `lde/release-2026-12-24` (release PR #119 merged by Lynn 2026-12-24, 7dde998, main merged in; was tip f253159; the sidebar files are untouched there, only
  README, AGENTS.md and CHANGELOG overlap). Story branches `lde/scroll-<id>-<slug>` from `origin/lde/release-2026-12-25`; PR base the release branch. #125 is retargeted to main: the
  release PR for Lynn.

## Order (ids are per spec, `spec-sidebar-scroll`)

1. Story 1 (the view, markers, follow, hit tests): `/bmad-build _bmad-output/specs/spec-sidebar-scroll 1`. Merged (#126, 30ffd36).
2. Story 2 (the wheel), after 1 is merged: `/bmad-build _bmad-output/specs/spec-sidebar-scroll 2`. Merged (#127, 44091cf).

## Rules

- The repo is public: synthetic names only; nothing about the state of her systems in code, tests, README, CHANGELOG or PR text.
- Nothing in a build or a test contacts GitHub, Jenkins or any company service. Tests run on throwaway tmux servers, one at a time, with the hash of
  `~/Dev/vmConfig/tabrail-groups.conf` around each; never `tabrail-tmux restart` or anything against the default socket; never run a binary from `target/release/deps`.
- `test/tabrail-test-lib` is 109 lines: a new helper goes in a sibling file.
