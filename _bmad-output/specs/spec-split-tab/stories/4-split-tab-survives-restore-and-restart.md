---
title: 'A split tab survives a save, a restore and a restart'
type: 'chore'
created: '2026-12-19'
status: 'in-progress'
baseline_commit: '89734701556463047a249f19dc1ae048d51b4ddf'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-split-tab/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Lynn restores her tabs after every reboot and restarts tabrail after every update: a split tab must come back as it was, and a restart must never touch a work pane (GitHub issue #94; the restart bug of issue #96 is spec-restore story 2).

**Approach:** Tests first: save a split tab with resurrect, restore it on a fresh server, run `tabrail-tmux restart` on it, and fix what they show.

## Boundaries & Constraints

**Always:**
- A throwaway server (`tabrail-test-lib`, `tabrail-restore-test` is the pattern for resurrect with `@resurrect-dir` of its own, and `tabrail-claude-keep-test` of spec-restore for Claude stubs) with: one tab split three ways (two shells in different folders and a stub `claude` that resumes by `--resume ID`), a one-pane tab, and the sidebars. Save (the resurrect `save.sh`, as the test does), kill the server, start a new one, restore, wait for `tabrail-tmux ensure` as the tests do. After it: each window's pane count, the layout (`window_layout` of the work area's panes, relative sizes within a cell each), each pane's folder and command, the sidebar's width and place, the reader strip or slot's size and place, `@sidebar_width`, `@group`, and each Claude stub resumed with its own id (spec-restore story 3) all as before the save.
- `tabrail-tmux restart` on a split tab: every work pane keeps its process id and its screen text, only sidebars and slots are renewed; the sidebar and strip sizes are unchanged; no pane marked `@sidebar` that was not one (spec-restore story 2 is the guard; this test drives it through a split tab).
- Whatever breaks is fixed in the smallest place the test shows (a hook, `ensure`, a layout rule), each fix with its own check; a finding that needs a design decision is written in the story's notes and reported to the orchestrator, not guessed.
- No real `claude`, no resurrect restore of her saves, no touching her live tmux or `~/.local/share/tmux/resurrect`. Files under 100 lines (the test in two files), README (what a restore and a restart do to a split tab), CHANGELOG line with a `Check:` bullet (split a tab, save with continuum or by hand, `tabrail-tmux restart`: the panes and their programs are alive; after a reboot the split is back).

**Never:** a change to tmux-resurrect or continuum, restoring more than resurrect does (zoom state, a half-typed command), a test against her live server.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Restore | a saved three-pane tab | same panes, folders, commands, layout | N/A |
| Restart | a split tab | work panes untouched, sidebars and slots renewed | N/A |
| Claude panes | two stubs in the tab | each `--resume` its own id | no record: `--continue` |
| Strip | the reader strip across the bottom | where it was | N/A |

</frozen-after-approval>

## Code Map

- `test/tabrail-restore-test` and `-restore-*`, `tabrail-groups-keep-test`, `tabrail-ensure-test`; `tabrail-tmux` (`ensure` :40-77, `restart` :78-80, `reap` :81); `tabrail-resurrect.tmux`; `tabrail-claude-keep`/`tabrail-claude-resume` (spec-restore story 3); `README.md` (:563-596 restore), `AGENTS.md`.

## Tasks & Acceptance

**Execution:**
- [ ] `test/tabrail-split-restore-test` (+ a second file) -- save, restore, restart on a split tab
- [ ] the fixes it shows, each with a check
- [ ] README, CHANGELOG

**Acceptance Criteria:**
- Given a saved split tab, when it is restored and tabrail restarted, then panes, folders, commands, layout and the sidebar and strip places are as saved and each Claude stub resumed its own id.
- Given every other test, then no FAIL.

## Verification

**Commands:**
- `test/tabrail-split-restore-test`, `tabrail-restore-test`, `tabrail-ensure-test`, `tabrail-split-test`, `tabrail-panes-test`, then every `test/*-test`, one at a time -- expected: no FAIL.
