# Release queue: chat gate, release 2026-12-26 (orchestrator to builder)

Same model as release 2026-12-25 (`release-queue-2026-12-25.md`): the orchestrator (the spec chat) owns SPEC.md, stories.yaml, .memlog.md and this file; the
builder (Lynn's chat in `~/Dev/tabrail-build`) builds one story per PR into the release branch, started only after the orchestrator says the previous PR is merged.
Lynn merges the release PR into main; nobody else pushes to main. Never edit, build, test or git in `~/Dev/tabrail`.

## Branches

- Release branch `lde/release-2026-12-26`, from main at 9e94cef (release 2026-12-25 merged). Story branches `lde/gate-<id>-<slug>` from `origin/lde/release-2026-12-26`;
  PR base the release branch, titles terse, "part of #128" in the body (#128 stays open until the look, Obsidian and browser specs are live).

## Order (ids are per spec, `spec-chat-gate`)

1. Story 1 (the settings file and page): `/bmad-build _bmad-output/specs/spec-chat-gate 1`. Merged (#133, fe01e33).
2. Story 2 (a chat's values and the PreToolUse hook), after 1 is merged: `/bmad-build _bmad-output/specs/spec-chat-gate 2`. Merged (#134, 7b67e64).
3. Story 3 (the git side), after 2: `/bmad-build _bmad-output/specs/spec-chat-gate 3`. Merged (#135, f74cecd).
4. Story 4 (the chat's menu and key), after 3: `/bmad-build _bmad-output/specs/spec-chat-gate 4`. Merged (#136, fa25503).
5. Story 5 (what waits is on the tab), after 4: `/bmad-build _bmad-output/specs/spec-chat-gate 5`. Merged (#137, ef0decc).
6. Story 6 (review in lazygit), after 5: `/bmad-build _bmad-output/specs/spec-chat-gate 6`. Merged (#138, 1ff8eb3).

## Rules

- The repo is public: synthetic names only; nothing about the state of her systems in code, tests, README, CHANGELOG or PR text.
- Nothing in a build or a test contacts GitHub, Jenkins or any company service, pushes to a real remote, or reads her `settings.json` or settings file. Scratch repos with a local bare
  remote; `XDG_CONFIG_HOME` and `CLAUDE_CONFIG_DIR` are the test's own. Tests run on throwaway tmux servers, one at a time, with the hash of
  `~/Dev/vmConfig/tabrail-groups.conf` around each; never `tabrail-tmux restart` or anything against the default socket; never run a binary from `target/release/deps`.
- Nothing wires the hook into her `~/.claude/settings.json` or sets `core.hooksPath` anywhere: `tabrail-gate setup` prints it, wiring is her go-live step with the project defaults for vmConfig and tabrail first.
- `test/tabrail-test-lib` is 109 lines: a new helper goes in a sibling file.
