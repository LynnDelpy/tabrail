# State rules

Two tables: what `tmux-claude-state` writes per event (CAP-1..4), and what the sidebar shows from
`@claude` plus Claude's session record (CAP-5, CAP-6). Today's rules not listed here stay as they are.

## Hook events

Every row that sets `@claude` also sets `@claude_at` to now. "Subagent" = the input carries `agent_id`.

| Event | Condition | `@claude` | Also |
|---|---|---|---|
| PreToolUse, PostToolUse, PostToolUseFailure | subagent | unchanged | no tmux call at all (no redraw either) |
| PreToolUse | main, `@claude` done, idle, failed or unset | by tool, as today | `@claude_since` now; drop `@claude_took`, `@claude_error` |
| PreToolUse | main, otherwise | by tool, as today | - |
| PostToolUse | main | thinking | new turn as PreToolUse when done, idle, failed or unset |
| PostToolUseFailure | main, `is_interrupt` true | idle | - |
| PostToolUseFailure | main, `is_interrupt` false | thinking | - |
| StopFailure | - | failed | `@claude_took` as Stop computes it; `@claude_error` = `error`; `@claude_waits` as for done, if the hook sets it |
| UserPromptSubmit, SessionStart | - | as today | drop `@claude_error` |
| SessionEnd | - | unset, as today | drop `@claude_error`, `@claude_at` |
| Notification, Stop | - | as today (Notification also from a subagent) | - |

## Sidebar override

Only while `claude` is the tab's foreground program, as today. `R` = the record's `status`, `Rt` =
its `statusUpdatedAt` in seconds, `A` = `@claude_at`. "Newer" = `A` set, `Rt > A` and `now - Rt >= 3`.
First matching row wins; no row matches = today's status.

| `@claude` | `R` | When | Shows | Colour |
|---|---|---|---|---|
| failed | any | always | `✗ <@claude_took>` | fail |
| done, idle | shell | always | `⚙ shell <now - Rt>` (PR #54) | busy |
| done, idle | busy | `now - Rt >= 3` | `⧉ agents <now - Rt>` | busy |
| working (thinking … delegating), waiting | shell | newer | `⚙ shell <now - Rt>` | busy |
| working, waiting | idle | newer | `◇` | dim |
| waiting | busy | newer | `… <now - @claude_since>` | busy |

Prefix-Tab tree (`~/Dev/vmConfig/tmux-formats.conf`): `failed` reads `✗ <@claude_error> after <@claude_took>`;
no record rules there.
