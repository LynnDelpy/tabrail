---
title: 'The most urgent Claude gives the tab its state'
type: 'feature'
created: '2026-12-19'
status: 'in-progress'
baseline_commit: 'f0dea8d0789edc5857b2887ba5bdbba4829a18bf'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-split-tab/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The Claude state hook writes window options, so two Claudes in one window overwrite each other and the row shows whichever spoke last (GitHub issue #94).

**Approach:** Each Claude writes its own pane options; the window's `@claude*` options, which the sidebar, Alt+0 and the tree read, become the most urgent pane's. A window with one Claude behaves exactly as today.

## Boundaries & Constraints

**Always:**
- The hook is `~/Dev/vmConfig/tmux-claude-state` (74 lines, her live config): it keeps its one tmux client per event and reads nothing first for a window with one content pane (the collected `set` commands, `if -F` conditions in the tmux command list, formats for the decision). Per event it sets the same options `-p` on `$TMUX_PANE` as it sets `-w` today (`@claude`, `@claude_at`, `@claude_since`, `@claude_took`, `@claude_error`) and the window options become those of the winning pane: waiting, failed, done, working (thinking, writing, running, reading, searching, delegating), idle, ties by the oldest `@claude_since`. If the format language cannot decide the winner without reading the other panes, one `list-panes` read is allowed only when the window has two or more content panes (`#{window_panes}` minus the sidebar, reader/slot and corner), and the notes say so.
- `SessionEnd` unsets the pane's options and the window's become the next winner's, or unset when none is left. `@claude_waits` and `@finished` (written elsewhere: read `~/Dev/vmConfig/tmux-claude-state*` and `~/Dev/tabrail` for every writer of `@claude*`, `@finished`) follow the same rule or stay window-level as they are, whichever the code shows is right; say which in the notes.
- All existing tests (`tmux-claude-state-test`, `-test-turns`, tabrail's `tabrail-claude-test`) stay green unchanged; new cases: two Claudes (one waiting, one working: the window waits; the waiting one ends: the window works; both done: the older `@claude_since` wins; one `SessionEnd`: the other's state), three Claudes, a window with a shell and one Claude (as today), a pane killed without `SessionEnd` (a stale pane option is ignored when its pane is gone: the window option is recomputed from live panes at the next event). Stub `claude` and a throwaway server only.
- vmConfig flow: `lde/` branch, PR, `gh pr merge --merge`, `git switch main && git pull --ff-only`, her `tabrail-groups.conf` untouched (hash around the tests). tabrail repo: README and CHANGELOG lines (the hook is in vmConfig: say what it now writes), the story's notes.

**Never:** a second tmux client per event, a change to the states themselves (spec-claude-stale-state's rules), breaking `@claude*` as window options for a one-Claude window, a real Claude.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| One Claude | as today | window options as today | N/A |
| Two, one waits | waiting and thinking | window `@claude` waiting, its `@claude_since` | N/A |
| Both done | two `done` | the older since | N/A |
| One ends | `SessionEnd` of the winner | the other's state | window unset if none |
| Pane gone | killed, no `SessionEnd` | recomputed at the next event | N/A |

</frozen-after-approval>

## Code Map

- `~/Dev/vmConfig/tmux-claude-state` (:19-27 the collected `set -w` helpers `setw`/`unsetw`/`state`/`turn`/`took`, :29-74 the events), `tmux-claude-state-test`, `-test-lib`, `-test-turns`; `~/Dev/vmConfig/tmux-formats.conf` (the Tab tree reads `@claude`); tabrail `src/status.rs` and `tabrail-jump` (readers of `@claude`, `@claude_waits`), `test/tabrail-claude-test`.

## Tasks & Acceptance

**Execution:**
- [ ] `tmux-claude-state` -- per-pane options and the window's winner
- [ ] `tmux-claude-state-test-turns` (or a new `-multi` file) -- the matrix
- [ ] tabrail: README, CHANGELOG, story notes

**Acceptance Criteria:**
- Given two Claude stubs in one window, when their hooks run in any order, then the window's state is the most urgent pane's and a one-Claude window is unchanged.
- Given the tests, then all of vmConfig's `tmux-claude-state-test*` and tabrail's `tabrail-claude-test` are green, her groups file unchanged.

## Verification

**Commands:**
- `~/Dev/vmConfig/tmux-claude-state-test`, `-test-turns`, the new multi file; tabrail `test/tabrail-claude-test` and `tabrail-jump-test`; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf` -- expected: no FAIL.
