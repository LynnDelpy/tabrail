# Release queue: GitHub issues #96, #95 and #94, release 2026-12-19 (orchestrator to builder)

Same model as release 2026-12-18 (`_bmad-output/specs/spec-dashboard/release-queue.md`): the orchestrator (the spec chat, session
`bash command context logging`) owns SPEC.md, stories.yaml, .memlog.md and this file; the builder (`tabrail-build-49`, cwd
`~/Dev/tabrail-build`) builds one story per PR into the release branch, started only after the orchestrator says the previous PR is
merged. Lynn merges the release PR into main; nobody else pushes to main. Never edit, build, test or git in `~/Dev/tabrail`.

## Branches

- Release branch `lde/release-2026-12-19` (draft PR #101, base `lde/release-2026-12-18` while that release PR #87 is unmerged; the
  orchestrator retargets it to main afterwards). Story branches `lde/restore-<id>-<slug>`, `lde/progress-<id>-<slug>`,
  `lde/split-<id>-<slug>` from `origin/lde/release-2026-12-19`; PR base the release branch. vmConfig parts: own `lde/` branch, PR,
  `gh pr merge --merge`, `git switch main && git pull --ff-only`, her `tabrail-groups.conf` never touched.

## Order (ids are per spec, not the order)

1. `spec-restore` 1 (the hub's client invisible to continuum), 2 (never a sidebar in a work pane), 3 (restored Claude resumes its own conversation; vmConfig entry last)
2. `spec-progress` 3 (downloads in the CI panel: vmConfig only, no conflict with Rust work)
3. `spec-progress` 1 (the row shows a pane's progress), then `spec-split-tab` 1 (one row with a count): both touch model.rs and row.rs, one after the other
4. `spec-split-tab` 2 (the hook: most urgent Claude), 3 (split, close, move from the keyboard)
5. `spec-progress` 2 (the hub reads OSC 9;4; starts with a measurement and may end in a report instead of code)
6. `spec-split-tab` 4 (restore and restart of a split tab: needs restore 2 and 3 merged)

Run `/bmad-build _bmad-output/specs/spec-<name> <id>` for each, the full process (planning is done: implement, review, patch round).
Optional at the very end: the `tabrail-dash-ci-test` diagnostic PR (branch `lde/dash-ci-test-parts`), only after Lynn merged release 2026-12-18.

## Rule: vmConfig entries that name a file of this release

A vmConfig PR whose entry names a file this release adds (restore story 3: `tabrail-claude-resume`) is opened by the builder and never merged by it. The spec chat merges and pulls it only when `test -x` of that file holds on Lynn's live ~/Dev/tabrail (she merged the release PR and pulled). Go-live order for her: pull tabrail, then vmConfig, build, `tabrail-tmux restart`, Ctrl+Space `r`.

## Amendments by the spec chat (2026-12-20, for Lynn's veto; the stories' frozen text is not edited)

- Split story 1 turned round the old `tabrail-jump-test` check G (claude in a pane not active: not counted): the story's matrix says the tab is found, the old check said not. Accepted.
- Split story 2 also makes `idle` give way: when the window's winning state is `idle` and the active pane is not the Claude, the row shows the active pane's own status (timer, failure) as before; every other Claude state still comes first. A separate commit with pinned tests (`status.rs`).
- Split story 3 also makes Alt+0 and the agents panel's Enter select the Claude pane whose own `@claude` is the window's winner (after `select-window`), so an answer typed after the jump reaches that Claude.
