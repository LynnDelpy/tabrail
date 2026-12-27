---
id: SPEC-chat-gate
companions:
  - push-gate.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete contract for what to build, test and validate. Derived from `.memlog.md`.

# Chat gate: what a Claude chat may push, and a place to review it

## Why

Lynn works the whole day in tabrail with a dozen Claude Code chats. A chat pushes or merges by habit (`git push`, `gh pr merge`), and she finds out afterwards. She wants each chat to have its own setting for it, default blocked; when a chat wanted to push and may not, she sees what waits, looks through it and pushes it herself in lazygit. GitHub issue #128 (herdr-like workspace) asks for this as parts 1 to 4 of seven; the look, Obsidian and the browser are later specs. Every feature is to be switched on or off in one settings table.

## Capabilities

- **CAP-1**
  - **intent:** One page shows every feature this spec adds with its state, and says what is missing where one is off.
  - **success:** `tabrail --settings` on a throwaway server lists the gate, the menu and the review as rows with on or off, their value and, where off, the reason (`needs jq`, `needs lazygit`, `needs hook in settings.json`); a key switches a row and the file keeps it over a server restart; the existing `@tabrail_*` commands show read-only with their value or `not set`; the page says the gate is not a security boundary.
- **CAP-2**
  - **intent:** Every Claude chat has its own push and merge values, blocked, once or allowed, read at every call, with a default per project and a global one.
  - **success:** With two Claude panes in one throwaway server, setting one to allowed leaves the other blocked; the value read by the hook at the next call is the new one, no restart; a pane with no value takes the project's line (by origin URL) in the settings file, else the file's global value, else blocked; a restart of the tmux server leaves every chat blocked again (companion: resolution).
- **CAP-3**
  - **intent:** While a chat's value is blocked, Claude's own `git push`, `gh pr merge` and the like are refused with a reason that tells it to commit and leave the push to Lynn.
  - **success:** The PreToolUse hook, fed the JSON Claude Code sends for the Bash tool, exits 2 with the reason on stderr for each command form in the companion's table while blocked, exits 0 for allowed, lets exactly one through for once, and costs a command that is no push or merge no tmux call; `git status`, `echo git push` are not pushes the table counts (companion: forms); a directory or an option value the parser cannot read never picks a more permissive project line, and a merge in a function body counts as one that may repeat (story 7).
- **CAP-4**
  - **intent:** What the hook does not recognise is caught where git runs it: a pre-push hook refuses a push made by Claude and never one made by Lynn.
  - **success:** In a scratch repo with a local bare remote, a push with `CLAUDECODE=1` is refused by the hook while the chat is blocked, the commit stays; the same push without `CLAUDECODE` goes through; `git -C DIR push` and a script that pushes are refused the same; a repo's own `hooks/pre-push` still runs first and its refusal stands; allowed passes, once passes one.
- **CAP-5**
  - **intent:** The chat's values are set from its tab: the tab's right-click menu and a key.
  - **success:** The right-click menu of a tab whose pane runs Claude has `Push` and `Merge` entries with blocked, once, allowed and default, meaning no value of its own (the current one marked); choosing one sets the chat's pane option and the next call sees it; in a split tab with two Claudes the entry acts on `Tab::jump_pane`; a tab with no Claude has no entry; a real right click through the outer server and the menu file (`menu.rs`) prove it.
- **CAP-6**
  - **intent:** A refused push marks its tab as needing Lynn and says how many commits wait.
  - **success:** After a refused push of 2 commits the tab's sidebar row shows a mark and the count (`⇡2`, in front of the status as the progress mark is, within `row.rs`'s width rules; rows stay one line) and the agents panel shows `push blocked, 2 commits` as that agent's note; once the commits are pushed by Lynn and the review has counted 0, mark and note are gone; a tab that never had a refusal draws byte for byte as before (the pinned row tests).
- **CAP-7**
  - **intent:** From that mark Lynn opens the repo in lazygit in a popup, looks through what waits and pushes it herself.
  - **success:** The marked tab's menu entry `Review`, the key and `r` on its row in the dashboard's agents panel run `display-popup -E` with `lazygit -p REPO` in the repo the refusal came from, with `CLAUDECODE` unset so her push goes through the pre-push hook; when the popup closes the count is read again, and 0 clears the mark (a fake `lazygit` that pushes, and one that does not).

## Constraints

- State of a chat lives where companion `push-gate.md` says: a pane option per chat (never `@claude*` or `@pclaude*`), the project and global defaults and the on or off of each feature in tabrail's own settings file (XDG config dir), shared by the hooks, the menu and the page; no daemon. The existing `@tabrail_*` options keep their meaning; names listed in AGENTS.md.
- tabrail never edits `~/.claude/settings.json` or her git config: `tabrail-gate setup` prints the entries (the PreToolUse hook; the env for the git side) and the table says what is missing. Her `settings.json` is not versioned (vmConfig `setup.md` H2): wiring it is her go-live step.
- The git side is set for Claude's processes only (env in `settings.json`), never `core.hooksPath` globally, and calls the repo's own pre-push hook first.
- The hook adds nothing a non-matching Bash call can feel (one read of its JSON, no tmux call); a push or merge costs one tmux call. The sidebar learns the waiting count through the frame's one `list-panes` ask (one more field, as `@progress`), no call per redraw; `tabrail-perf-test` at 75 tabs, ABBA, no regression.
- The dashboard page shows the waiting line and has one new key, `r` on a marked agents row, that starts the review; Enter and a click switch tab as before. That key is the one exception to spec-dashboard's non-goal of acting on git from the page.
- Default blocked, push and merge each. A project default (origin URL) is how a config repo is always pushed. Go-live sets one for vmConfig and tabrail before the hook is wired.
- Public repo: synthetic names only (`org-a/repo-a`, a local bare remote); tests on throwaway servers and scratch repos, one at a time, her groups-file hash around each; files under 100 lines; README, AGENTS.md and CHANGELOG with `Check:` bullets.

## Non-goals

- A security boundary: `git push --no-verify`, `gh api`, an MCP tool or the setting itself get past it; server-side branch protection is for what must never be pushed.
- Telling the chat after Lynn pushed (Claude Code has no way in), switching Claude's permission mode, pushing or merging from the dashboard (its one key starts the review, which Lynn pushes from).
- Panel choice and plain-command panels (a `btop`), themes, shapes per state, notifications, `?` keys, Obsidian and the browser: later specs of issue #128.
- Gating other tools than Bash (an MCP github tool), other forges than the forms in the companion, a per-branch value.

## Success signal

On f4l002 with the hook wired and defaults set for vmConfig and tabrail, a chat in another repo that runs `git push` is refused and its tab says `push blocked, N commits`; Lynn opens the review from the tab's menu, pushes in lazygit, the mark goes, and a chat set to allowed pushes as before.

## Assumptions

- A chat is a pane running `claude`; a split tab with two has two values. `once` is one push or one merge, consumed where it happens. A restored chat is blocked again.
- A project is a repo by its origin URL (every worktree and clone of it is one project).
- Waiting commits: `git rev-list --count HEAD --not --remotes` in the repo of the refused command, counted at a refusal and when the review closes.
- lazygit is on PATH; the review popup runs in her environment, not Claude's.
- Project defaults of allowed for vmConfig and tabrail are set at go-live, before the hook is wired.

## Open Questions

1. Which further merge or push forms (glab, other forges) belong in the table.

Closed 2026-12-26 by Lynn: pushes of the builder and the spec chat in tabrail and vmConfig stay unasked (project default allowed); the review starts from the dashboard too (key `r`).
