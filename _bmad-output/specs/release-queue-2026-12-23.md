# Release queue: GitHub issue #114, release 2026-12-23 (orchestrator to builder)

Same model as release 2026-12-19 (`release-queue-2026-12-19.md`): the orchestrator (the spec chat) owns SPEC.md, stories.yaml, .memlog.md and this
file; the builder (Lynn's chat in `~/Dev/tabrail-build`) builds one story per PR into the release branch, started only after the orchestrator says
the previous PR is merged. Lynn merges the release PR into main; nobody else pushes to main. Never edit, build, test or git in `~/Dev/tabrail`.

## Branches

- Release branch `lde/release-2026-12-23` (draft PR, base main). Story branches `lde/backup-<id>-<slug>` from `origin/lde/release-2026-12-23`; PR base the
  release branch. vmConfig parts: own `lde/` branch, PR, `gh pr merge --merge`, `git switch main && git pull --ff-only`, her `tabrail-groups.conf` never touched.

## Order (ids are per spec)

1. `spec-backup-panel` 1 (the backup panel, the git panel's twin): `/bmad-build _bmad-output/specs/spec-backup-panel 1`, the full process (planning is done: implement, review, patch round).
2. `spec-backup-panel` 2 (the default source in vmConfig, vmConfig only): ready-for-dev, after story 1 is merged; its `tmux.conf` line in a PR of its own once story 1 is live on her checkout.

## Rules

- The repo is public: synthetic names only (`backup-a`, `backup-b`, `boards.example`); no real host, tunnel, board or company name in code, tests, README, CHANGELOG, PR text.
- Nothing in a build or a test contacts a backup host, a metrics backend, Grafana or any company service; fakes and stubs only. Tests run on throwaway tmux servers,
  one at a time, with the hash of `~/Dev/vmConfig/tabrail-groups.conf` around each; never `tabrail-tmux restart` or anything against the default socket.

## Status

- 2026-12-23: story 1 merged (PR #117), story 2 merged (vmConfig PR #74 at a9baf24, tabrail PR #118); release PR ready for Lynn. Open: the `tmux.conf` line (`@tabrail_backup`) in its own vmConfig PR, only after she says story 1 is live on her checkout and her real run of the source looks right; issue #114 closes after her check.
