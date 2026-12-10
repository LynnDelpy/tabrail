---
title: 'The Claude state hook ignores subagents and hears every ending'
type: 'bugfix'
created: '2026-12-07'
status: 'in-progress'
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
- [x] `tmux-claude-state` -- read `agent_id`, `is_interrupt`, `error`; the rules above; header comment names every wired event and the new options -- SPEC CAP-1..4.
- [x] `tmux-claude-state-test-lib` (new) -- the shared setup moved out of `tmux-claude-state-test` (server, shim, `check`, `call`, `ran`, `opts`, `ago`); `call` passes `agent_id`, `is_interrupt`, `error` when set (e.g. env `AG`, `INT`, `ERR`), absent otherwise; `opts` leaves `@claude_at` out so the old expectations hold -- both test files under 100 lines.
- [x] `tmux-claude-state-test` -- sources the lib, checks unchanged.
- [x] `tmux-claude-state-test-turns` (new) -- one check per I/O row, plus `@claude_at` set to now by every row that sets `@claude` and absent after SessionEnd.
- [x] `tmux-formats.conf` -- `failed` reads `✗ <@claude_error> after <@claude_took>` in the tree.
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

## Implementation Notes

- Edited in a separate worktree, `~/Dev/vmConfig-hook` on `lde/claude-state-hook`, as the Boundaries
  require: every running Claude runs this hook out of `~/Dev/vmConfig`'s working tree, so a
  half-edited file there breaks every tab. Merged as vmConfig PR #22 (`c15dc8a`) and pulled into the
  live tree, so the hook is live; `tmux-formats.conf` went with it.
- `tmux-claude-state` 74 lines, `-test` 68, `-test-lib` 42, `-test-turns` 61. 33 ok and 16 ok, both
  exit 0. The Design Notes' `if -F` command is built in a variable so the line stays inside the
  file's own width (119 columns, the unchanged `jq` line).
- `state()` is the only path that writes `@claude`, and it writes `@claude_at` with it, so no event
  can set a state without saying when. `took()` is shared by `Stop` and `StopFailure`, so the two
  cannot drift. The subagent filter sits above the parked-job lookup, so such an event costs one `jq`.
- Five mutations, each reverted after, to show the checks bite: no subagent filter fails 4 checks;
  `state` without `@claude_at` fails 12; `PostToolUse` without the new-turn reset fails 4; the
  interrupt branch collapsed to `thinking` fails 1; `SessionEnd` keeping `@claude_at` fails 1 in each
  file. The hook was restored byte for byte after each (md5 compared, not `git checkout`, which would
  have taken unstaged work with it).
- The tree format was checked by rendering it on a throwaway server rather than by reading the format
  string: `failed` reads `✗ rate_limit after 2m5s`, and `done` and the `*ing` states are unchanged.
- Confirmed live, read-only, on this session's own tab: `@claude thinking`, `@claude_at 1796913285`,
  `@claude_since 1796912775`. So the new hook runs clean on real Claude Code payloads and `@claude_at`
  is being written per event while `@claude_since` stays at the turn's start.

## Left for Lynn

- **`~/.claude/settings.json` is not done, on purpose.** That file configures the Claude Code harness
  itself -- which hooks run on which tool events, for every session on this machine -- and this story
  reached this session through an agent queue rather than from Lynn. Harness config does not get
  edited on an agent's say-so, so the task box stays unchecked and the command is below. It is also
  the order the story asks for ("Merge the hook before wiring the new events in settings.json"), and
  the merge is done.

```
jq '.hooks.PreToolUse += [{matcher: "*", hooks: [{type: "command", command: "~/Dev/vmConfig/tmux-claude-state", timeout: 5}]}]
  | .hooks.PostToolUseFailure += [{matcher: "*", hooks: [{type: "command", command: "~/Dev/vmConfig/tmux-claude-state", timeout: 5}]}]
  | .hooks.StopFailure += [{hooks: [{type: "command", command: "~/Dev/vmConfig/tmux-claude-state", timeout: 5}]}]'   ~/.claude/settings.json > /tmp/settings.json && jq -e . /tmp/settings.json >/dev/null &&
  mv /tmp/settings.json ~/.claude/settings.json
```

  Tested against a copy of the real file, not the file: `.hooks` goes from 7 keys and 8 entries to 9
  keys and 11, `PreToolUse` and `StopFailure` appear, `jq -e '.hooks.PreToolUse and .hooks.StopFailure'`
  returns true, and a set difference of every before-entry against the after-file comes back empty, so
  nothing of claude-journal's or bmad-loop's is dropped or reordered. That copy also confirms CAP-7
  from the Intent: `.hooks` today has no `PreToolUse` key at all, so the hook's whole PreToolUse branch
  (writing, running, reading, searching, delegating) has been dead in production.

  Check the shape of the existing entries before running it: `jq '.hooks | keys' ~/.claude/settings.json`
  and `jq '.hooks.PostToolUse' ~/.claude/settings.json`. `+=` adds and keeps what is there
  (claude-journal's and bmad-loop's entries), which is what the Boundaries ask; if `.hooks.StopFailure`
  is absent, `+=` on null creates the array.

- Two acceptance criteria follow from that step and cannot be met before it: `jq '.hooks | keys'`
  listing PreToolUse and StopFailure, and a new Claude's tab showing `⚙` on a Bash call (the story
  says Lynn checks that one; never drive her tmux).
- One assumption in the frozen Intent is unverified against a live payload: that a subagent's tool
  event carries `agent_id`. The filter is written to the spec, and the tests feed `agent_id`, but no
  real subagent payload was observed, and `PreToolUse` is not wired yet anyway. The ⚙ check above is
  what will confirm the key name; if a subagent still flips a done tab back to `thinking` afterwards,
  that field is the first thing to look at.
