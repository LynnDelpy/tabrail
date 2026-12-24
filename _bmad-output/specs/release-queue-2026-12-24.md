# Release queue: dashboard trim, release 2026-12-24 (orchestrator to builder)

Same model as release 2026-12-23 (`release-queue-2026-12-23.md`): the orchestrator (the spec chat) owns SPEC.md, stories.yaml, .memlog.md and this file; the
builder (Lynn's chat in `~/Dev/tabrail-build`) builds one story per PR into the release branch, started only after the orchestrator says the previous PR is merged.
Lynn merges the release PR into main; nobody else pushes to main. Never edit, build, test or git in `~/Dev/tabrail`.

## Branches

- Release branch `lde/release-2026-12-24` (from main at 6e9e534, draft PR). Story branches `lde/trim-<id>-<slug>` from `origin/lde/release-2026-12-24`; PR base the release branch.
  vmConfig parts (story 1): own `lde/` branch, PR, the spec chat reviews, then `gh pr merge --merge`, `git pull --ff-only`, her `tabrail-groups.conf` never touched.

## Order (ids are per spec, `spec-dashboard-trim`)

1. Story 1 (vmConfig only: `tabrail-git/source`, the PR filter): `/bmad-build _bmad-output/specs/spec-dashboard-trim 1`. Smallest; Lynn's real check is the count comparison in the story. Merged (vmConfig PR #75, 84674f5) after her probe: seven counts, no error text. Stories are built by `/bmad-build _bmad-output/specs/spec-dashboard-trim N`.
2. Story 2 (the CI legend): `/bmad-build _bmad-output/specs/spec-dashboard-trim 2`. Merged (#121, c3b3cfb).
3. Story 3 (btop out): `/bmad-build _bmad-output/specs/spec-dashboard-trim 3`, after 2 is merged (both touch the dashboard tests). Then story 4 (the backup panel: overview list, problems behind Enter), then story 5 (the source prints `item` rows; vmConfig, built after 4, merged only after Lynn has 4 live). Order: 1, 2, 3, 4, 5 (btop out before the backup overview: story 4's tests are then written once against the final layout). Merged (#122, ee9e05d). Story 4 merged (#123, 486a26b). Story 5 built (vmConfig #76 and tabrail docs #124): docs merged (8d4e8b9), vmConfig #76 waits for Lynn to have story 4 live.

## Rules

- The repo is public: synthetic names only; no real org, team, host or company name in code, tests, README, CHANGELOG, PR text; nothing about the state of her systems.
- Nothing in a build or a test contacts GitHub, Jenkins or any company service; stubs and fakes only. Tests run on throwaway tmux servers, one at a time, with the hash of
  `~/Dev/vmConfig/tabrail-groups.conf` around each; never `tabrail-tmux restart` or anything against the default socket; never run a binary from `target/release/deps`.
