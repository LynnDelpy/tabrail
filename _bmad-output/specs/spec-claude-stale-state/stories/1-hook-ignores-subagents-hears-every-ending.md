---
title: 'The Claude state hook ignores subagents and hears every ending'
type: 'bugfix'
created: '2026-12-07'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-claude-stale-state/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-claude-stale-state/state-rules.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `~/Dev/vmConfig/tmux-claude-state` lets subagents' tool calls flip a done tab back to `thinking`, hears nothing when a turn ends by Esc or an API error, keeps an old prompt's start for a turn a task notification began, and never gets PreToolUse because `~/.claude/settings.json` lost that entry (SPEC CAP-1..4, CAP-7).

**Approach:** The hook follows `state-rules.md`'s "Hook events" table: drop subagent tool events, add `failed` (StopFailure), PostToolUseFailure, a new turn's own start, and `@claude_at` on every `@claude` write; settings.json wires PreToolUse, PostToolUseFailure and StopFailure to it; the prefix-Tab tree shows `failed`.

## Boundaries & Constraints

**Always:**
- At most one tmux call per event, none for a filtered subagent event; prints nothing; exits 0. The parked-job lookup (no `TMUX_PANE`) stays as is.
- Subagent = the input has a non-empty `agent_id`; filtered only for PreToolUse, PostToolUse, PostToolUseFailure. Notification counts from anyone.
- New turn (main PreToolUse or PostToolUse while `@claude` is done, idle, failed or unset): `@claude_since` now, `@claude_took` and `@claude_error` unset, decided inside tmux in the same call (the hook does not read tmux first).
- StopFailure: `failed`, `@claude_took` exactly as Stop computes it, `@claude_error` = the input's `error`. If the hook sets `@claude_waits` on Stop by then (spec-claude-jump story 2), StopFailure sets it the same way.
- `@claude_at` = `$EPOCHSECONDS` wherever `@claude` is set; SessionEnd unsets it with the others.
- Edit in a separate worktree of vmConfig: every running Claude runs the hook from `~/Dev/vmConfig`'s working tree, so a half-edited file there breaks every tab. Merge the hook before wiring the new events in settings.json.
- settings.json: add entries, never drop or reorder existing ones (claude-journal's, bmad-loop's); edit with jq into a temp file, check it parses, rename over.

**Never:** Change tabrail (`src/`, its README: stories 2 and 3); write `@claude_waits` unless the hook already does; read the screen, title or transcript; touch the default tmux socket or `~/.claude/sessions` in tests.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Subagent after Stop | `done`, PreToolUse Bash with `agent_id` | options unchanged, 0 tmux calls | N/A |
| Subagent prompt | Notification permission_prompt with `agent_id` | `waiting`, `@claude_at` now | N/A |
| New turn | `done`, `@claude_since` 1 h ago, `@claude_took` 9s, `@claude_error` x; main PreToolUse Read | `reading`, since now, no took, no error | N/A |
| Same turn | `running`, since 60 s ago; main PostToolUse | `thinking`, since unchanged | N/A |
| Unset | no `@claude*`; main PostToolUse | `thinking`, since now | N/A |
| Interrupt | PostToolUseFailure `is_interrupt` true | `idle` | N/A |
| Tool failed | PostToolUseFailure `is_interrupt` false or absent | `thinking` | N/A |
| API error | StopFailure `error` rate_limit, since 125 s ago | `failed`, took `2m5s`, error `rate_limit` | since unset: took `0s` |
| Prompt | UserPromptSubmit after failed | `thinking`, no `@claude_error` | N/A |
| End | SessionEnd | no `@claude*` options at all | N/A |

</frozen-after-approval>

## Code Map

- `~/Dev/vmConfig/tmux-claude-state` (52 lines) -- the hook: one jq read (`\x1f`-joined), the parked-job lookup, `setw`/`unsetw` collecting into `c`, one `tmux set-buffer … "${c[@]}"`. Header comment lists the wired events.
- `~/Dev/vmConfig/tmux-claude-state-test` (98 lines, full) -- throwaway `-L` server, a tmux shim counting calls, `call EVENT [TOOL] [TYPE] [MESSAGE]`, `ran` (one call, buffer `x`), `opts` (the window's options on one line), `ago`.
- `~/Dev/vmConfig/tmux-formats.conf:6-7` -- `@claude_icon` per state; `@claude_tag` takes since for `*ing`, else took.
- `~/.claude/settings.json` `.hooks` -- tmux-claude-state on SessionStart, UserPromptSubmit, PostToolUse (`*`), Notification, Stop, SessionEnd; PostToolUseFailure has only claude-journal (tool matcher).

## Tasks & Acceptance

**Execution:**
- [ ] `tmux-claude-state` -- read `agent_id`, `is_interrupt`, `error`; the rules above; header comment names every wired event and the new options -- SPEC CAP-1..4.
- [ ] `tmux-claude-state-test-lib` (new) -- the shared setup moved out of `tmux-claude-state-test` (server, shim, `check`, `call`, `ran`, `opts`, `ago`); `call` passes `agent_id`, `is_interrupt`, `error` when set (e.g. env `AG`, `INT`, `ERR`), absent otherwise; `opts` leaves `@claude_at` out so the old expectations hold -- both test files under 100 lines.
- [ ] `tmux-claude-state-test` -- sources the lib, checks unchanged.
- [ ] `tmux-claude-state-test-turns` (new) -- one check per I/O row, plus `@claude_at` set to now by every row that sets `@claude` and absent after SessionEnd.
- [ ] `tmux-formats.conf` -- `failed` reads `✗ <@claude_error> after <@claude_took>` in the tree.
- [ ] `~/.claude/settings.json` -- after the merge: tmux-claude-state on PreToolUse (`*`), PostToolUseFailure (`*`, beside claude-journal's entry), StopFailure, timeout 5 like the others.

**Acceptance Criteria:**
- Given the vmConfig repo, when both test files run, then every line reads `ok` and each exits 0.
- Given settings.json after the change, when `jq '.hooks | keys'` runs, then it lists PreToolUse and StopFailure, and every entry that was there before is still there.
- Given a new Claude in a tab of the user's tmux after the merge, when it runs a Bash command, then its tab shows `⚙` (the user checks this; never drive their tmux).

## Design Notes

New-turn reset in the same tmux call, before `@claude` is overwritten (tmux 3.8):

```
if -F -t "$TMUX_PANE" '#{m/r:^(done|idle|failed)?$,#{@claude}}' \
  "set -w -t $TMUX_PANE @claude_since $now ; set -wu -t $TMUX_PANE @claude_took ; set -wu -t $TMUX_PANE @claude_error"
```

The filter goes before the parked-job lookup, so a subagent event costs one jq and nothing else.

## Verification

**Commands:**
- `cd <vmConfig worktree> && ./tmux-claude-state-test && ./tmux-claude-state-test-turns && wc -l tmux-claude-state*` -- expected: all `ok`, exit 0, every file under 100 lines.
- `jq -e '.hooks.PreToolUse and .hooks.StopFailure' ~/.claude/settings.json` -- expected: true.
