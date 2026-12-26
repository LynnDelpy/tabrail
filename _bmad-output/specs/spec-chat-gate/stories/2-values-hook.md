---
title: "A chat's values and the Claude side of the gate"
type: 'feature'
created: '2026-12-26'
status: 'ready-for-dev'
baseline_commit: '9e94cef'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/push-gate.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** nothing refuses a chat's `git push` or `gh pr merge`, and a chat has no setting of its own (SPEC CAP-2, CAP-3).

**Approach:** `tabrail-gate` (bash and `jq`, as vmConfig's `tmux-claude-state` is) with `check` (the PreToolUse hook: Claude Code's JSON on stdin, the Bash tool's `command` and `cwd`), `value KIND [PANE]` (the resolution of push-gate.md: the pane option, the project's line by `origin` URL, the file's global value, `blocked`; `$TMUX_PANE` unless a pane is named; no pane skips the first step), `set KIND VALUE [PANE]` (writes `@gate_push` or `@gate_merge` on the pane, then the `sidebar-refresh` buffer as `tabrail-act` does), `setup` (prints the PreToolUse entry for `settings.json`, never edits it; its command contains the text `tabrail-gate check`) and `project PUSH MERGE` (appends `project URL PUSH MERGE` to the settings file, URL this repo's `origin` exactly as `value` reads it, the folder made and nothing else of the file touched: the last line of a URL wins, so an append is the change; prints the line, exit 1 with one stderr line and nothing written for no origin or a value that is none of blocked, once and allowed). The resolution is a function in a file the next story's hook sources too. `check` parses the command into the forms of the companion's table (chained, `git -C`, `cd DIR &&`, `bash -c`, `gh api` PUT to `/merge`, `glab mr merge`), asks `value` once for a push or merge, and exits 2 with the companion's reason on stderr when blocked, 0 when allowed, 0 for `once` and consumes a merge's once (a push's once is the next story's). A command that is none of them exits 0 with no tmux call. No `jq`: exit 1 with one stderr line (a non-blocking error Claude Code shows), nothing refused. The page's `Push gate` row (story 1) reads this hook's wiring.

## Boundaries & Constraints

**Always:**
- Per-chat options are `@gate_push` and `@gate_merge` on the chat's Claude pane, never `@claude*` or `@pclaude*`; listed in AGENTS.md.
- The refusal text says to commit and leave the push to Lynn, and never how to change the setting.
- A feature switched off in the file passes everything and writes nothing.
- A push or merge costs one tmux call at most; a non-matching command costs none (a `tmux` stub in a folder of its own counts the calls).
- Files under 100 lines; tests on a throwaway server and scratch repos (a local bare remote), one at a time, her groups hash around each; README, AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** edit `settings.json`; read her real file; a daemon; push anywhere real.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Push blocked | `git push origin main`, value blocked | exit 2, reason on stderr | N/A |
| Forms | `git -C d push`, `cd d && git push`, `a; git push`, `bash -c 'git push'` | exit 2 | N/A |
| Merge | `gh pr merge 5`, `gh api -X PUT repos/o/r/pulls/5/merge`, `glab mr merge 5` | exit 2 | N/A |
| Not one | `git status`, `git pull`, `gh pr view 5`, `git merge x` | exit 0, no tmux call | N/A |
| Text | `echo "git push"` | the table's chosen outcome, pinned by a test | N/A |
| Allowed | value allowed | exit 0 | N/A |
| Once | merge, once | exit 0, then blocked at the next call | N/A |
| Two chats | pane A allowed, pane B blocked | each its own at the next call, no restart | N/A |
| No option | project line allowed for the origin URL | allowed; a worktree of the same repo too | N/A |
| Global | no pane option, no line, file says allowed | allowed | N/A |
| Restart | tmux server restarted | blocked again | N/A |
| No pane | no `TMUX_PANE` | the project line, else the global value | N/A |
| Project line | `project allowed allowed` in a repo, then `value push` there and in a worktree of it | the file has `project ORIGIN allowed allowed`, the folder made, the other lines as they were; allowed; another repo blocked | no origin or a junk value: exit 1, one stderr line, nothing written |
| Feature off | file says off | exit 0 for a push | N/A |
| No jq | PATH without it | exit 1, one stderr line | N/A |

</frozen-after-approval>

## Code Map

- `tmux-claude-state` in vmConfig (read only: a hook that reads Claude Code's JSON with `jq` and acts on `$TMUX_PANE`), `tabrail-progress` (a script that writes a pane option and checks its arguments), `tabrail-act` (`refresh`), story 1's settings reader (bash), AGENTS.md's tmux pitfalls (a pane's own option shadows the window's; `@claude*`).
- Story 1's file (README, AGENTS.md): lines `gate|menu|review on|off`, `push|merge blocked|once|allowed`, `project URL PUSH MERGE`; the last line of a key wins; a blank is a space, a tab or a CR. Its bash reader `tabrail-settings-read` (`settings_get KEY DEFAULT [VALUE...]`, `settings_project URL push|merge`, the answer in `REPLY`, no fork) is what `value` and `check` source. The page counts the hook as wired where `$CLAUDE_CONFIG_DIR/settings.json` (else `~/.claude/settings.json`) holds the text `tabrail-gate check` (`HOOK` in `src/settings/env.rs`), and its fix line says `DIR/tabrail-gate setup`: `setup` must print an entry that has the text. README, AGENTS.md ("its one writer") and the reader's header say only the page writes the file: change each to the page and `project`'s append. A test pins the page's hook check on the real `setup` output and on a settings.json that names `tabrail-gate` without `check` (a permission entry for `tabrail-gate setup`): not wired (the reviewer's loosened match `tabrail-gate` passed every test of story 1).
- Tests: `test/tabrail-gate-test` (and a sibling file for the forms), the lib's `sock()` and throwaway server.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-gate` (`check`, `value`, `set`, `setup`, `project`) and the resolution file, the forms table pinned by tests, README, AGENTS.md (the options, the file), CHANGELOG with the `Check:` bullet (the setup output, a blocked `git push` in a scratch repo through the hook by hand).

**Acceptance Criteria:**
- Given each row of the matrix, then the exit status, stderr and the tmux call count.
- Given two throwaway panes with different values, then each hook call reads its own.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-gate-test`, `cargo test`, `test/tabrail-settings-test`, `test/tabrail-reader-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
