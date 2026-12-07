---
id: SPEC-claude-stale-state
companions:
  - state-rules.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Claude's tab state: stop it sticking, correct it when it does

## Why

Pain, for the one user of the sidebar. A tab's Claude state gets stuck: `… 17m` on a Claude that sits at its prompt, `● waits` after the question is gone, times counted from an old prompt. Live on 2026-12-07 two of four Claude tabs claimed `thinking` while idle. The hook (`~/Dev/vmConfig/tmux-claude-state`) only hears events, and some endings send none, while others come from subagents and overwrite the main turn. PR #54 covered only a done Claude's background shell. A wrong state sends the user to the wrong tab or makes them miss a finished one.

## Capabilities

- **CAP-1**
  - **intent:** A subagent's tool calls, background or not, never change the tab's state; only the main thread's do.
  - **success:** After Stop sets `done`, PreToolUse and PostToolUse carrying `agent_id` leave `@claude` `done` and `@claude_since` unchanged, and make no tmux call.
- **CAP-2**
  - **intent:** A turn ended by an API error shows as failed: `✗` and the turn's time in the fail colour in the sidebar, the error kind and the time in the prefix-Tab tree; Alt+0 treats it like done.
  - **success:** StopFailure with `error` `rate_limit` 3 min after the prompt gives `@claude` `failed`, `@claude_took` `3m0s`, `@claude_error` `rate_limit`; the row shows `✗ 3m0s`, the tree `✗ rate_limit after 3m0s`; Alt+0 visits it among the done tabs.
- **CAP-3**
  - **intent:** A tool the user interrupts (Esc) leaves the tab idle; a tool that fails otherwise leaves it thinking.
  - **success:** PostToolUseFailure with `is_interrupt` true gives `idle`; with it false, `thinking`.
- **CAP-4**
  - **intent:** A turn that starts without a prompt (a task notification waking Claude) counts its time from its own start.
  - **success:** With `@claude` `done` since an hour, a main-thread PreToolUse sets `@claude_since` to now and drops `@claude_took` and `@claude_error`; one while already working leaves `@claude_since` alone.
- **CAP-5**
  - **intent:** The sidebar corrects a working or waiting state that Claude's own session record contradicts, once the record has changed after the hook last wrote and held for the grace.
  - **success:** `@claude` `thinking` with `@claude_at` 100 and the record `idle` since 105: the row shows `◇` from 108 on, `… Nm` before; record `idle` since 95: `… Nm` stays.
- **CAP-6**
  - **intent:** While background agents run after the turn, the tab shows them instead of a bare done or idle.
  - **success:** `@claude` `done`, record `busy` since 4 min: the row shows `⧉ agents 4m` in the busy colour; record `idle`: `✓ took`.
- **CAP-7**
  - **intent:** The per-tool working icons (`✎ ⚙ ◎ ⌕ ⧉`) show again: PreToolUse reaches the hook, which `~/.claude/settings.json` lost.
  - **success:** In a new Claude, a Bash call shows `⚙` on its tab while the command runs.

## Constraints

- Corrections from the records are display-only in the sidebar, as in PR #54: the sidebar never writes `@claude*`. The tree and Alt+0 get only the hook fixes.
- The override matrix and the hook's event table are `state-rules.md`; it is the contract for both.
- The record overrides only when its `statusUpdatedAt` is later than `@claude_at` and at least 3 s old. No `@claude_at` (Claude started before the hook change), no record for the pane, no `status`, or an unknown one: today's behaviour.
- `failed` is never overridden. `done`/`idle` with a `shell` record keeps PR #54's `⚙ shell`, ahead of `⧉ agents`.
- Records are found as `src/shell.rs` finds them: `$CLAUDE_CONFIG_DIR` or `~/.claude`, `sessions/*.json`, the pane from `tmux`, a parked chat through `parkedJobId` → `jobId`.
- The hook makes at most one tmux call per event (none for a filtered one), prints nothing, exits 0. `agent_id` filters only PreToolUse, PostToolUse and PostToolUseFailure; a Notification always counts (a subagent's permission prompt waits on the user too).
- New window options `@claude_at` (epoch of the hook's last `@claude` write) and `@claude_error` (StopFailure's `error`); `@claude*` naming per AGENTS.md. `@claude_error` goes on UserPromptSubmit, SessionStart, SessionEnd and a new turn (CAP-4); SessionEnd drops `@claude_at`.
- Where the hook records a wait start for `done` (`@claude_waits`, spec-claude-jump CAP-4), `failed` gets the same.
- PreToolUse (matcher `*`), PostToolUseFailure (matcher `*`) and StopFailure are wired to the hook in `~/.claude/settings.json` (not versioned) like its other events; the existing entries, claude-journal's and bmad-loop's included, stay as they are.
- Files under 100 lines: `src/model.rs` (94) and `tmux-claude-state-test` (98) are full, so the status rules and the new hook checks go in new files.
- `README.md` is the behaviour reference: the status list, the hook's optional inputs (`failed`, `@claude_at`, `@claude_error`) and the Files table change with this work.
- Verification on throwaway tmux servers and temp `CLAUDE_CONFIG_DIR` records only; never the user's tmux or `~/.claude/sessions`.

## Non-goals

- The sidebar writing corrected states back into `@claude`.
- The record promoting a state: `waiting` with `dialog open` or `sandbox request` never makes a tab wait; `busy` never turns `idle` into working (except as `⧉ agents`).
- Reading the pane's screen, the terminal title or the transcript to guess the state.
- Per-subagent state, counts or names.
- The error kind in the sidebar row.

## Success signal

- On the user's tmux, a Claude whose turn ended while its background agent keeps working shows `⧉ agents` and then `✓`, never `… 17m`. Esc pressed mid-answer turns the row to `◇` within about 4 s.

## Assumptions

- `statusUpdatedAt` changes when `status` changes (PR #54 relies on the same); 3 s covers the gap between the hook's tmux call and Claude's record write.
- After Esc while Claude streams, the tree keeps the old state until Claude's next event (accepted with display-only).
- A main turn woken by a task notification shows `⧉ agents` until its first tool event (accepted).
