---
title: 'A split tab survives a save, a restore and a restart'
type: 'chore'
created: '2026-12-19'
status: 'done'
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
- [x] `test/tabrail-split-restore-test` (+ a second file) -- save, restore, restart on a split tab
- [x] the fixes it shows, each with a check
- [x] README, CHANGELOG

**Acceptance Criteria:**
- Given a saved split tab, when it is restored and tabrail restarted, then panes, folders, commands, layout and the sidebar and strip places are as saved and each Claude stub resumed its own id.
- Given every other test, then no FAIL.

## Verification

**Commands:**
- `test/tabrail-split-restore-test`, `tabrail-restore-test`, `tabrail-ensure-test`, `tabrail-split-test`, `tabrail-panes-test`, then every `test/*-test`, one at a time -- expected: no FAIL.

## Implementation Notes

- **The test:** `test/tabrail-split-restore-test` and its sourced `-restart`: tab 1 one pane, tab 2 two shells in two folders and a stand-in claude, tab 3 three stand-in claudes (one without a record), real sidebars and slots, `@sidebar_width` 30, groups; a real resurrect save, kill-server and restore with its own `@resurrect-dir` and vmConfig's entry patched into a copy (spec-restore story 3), then `tabrail-tmux restart`. The reader strip is a stand-in whose command line has the words resurrect's entry knows the real bar by, so it comes back as a slot and the bar moves in, as live.
- **What reading the code showed, and the fix:** a dragged sidebar width is the global `@sidebar_width`, which resurrect saves none of. It restores the layout before it types anything, so a restored sidebar found the option unset and shrank to 26. `tabrail-groups-keep` now saves it to a second file and sets it again: `width`, first in the pre-restore-pane-processes hook (before any sidebar starts, so no pane beside it moves), and `load` for a hook set by hand.
- **Found in review, older than this story:** `tabrail-groups-keep save` had no guard against a running restore (`tabrail-claude-keep` has one). A save in the middle of a restore wrote the tabs before they had their groups back. `save` now writes nothing while `@tabrail_restore` names a live process.
- **Deviation from the frozen text:** it asks for `window_layout` of the work area's panes; the test compares each pane's left, top, width and height within one cell instead, because a restore scales the windows again and the layout string (checksum, pane numbers) would differ for no visible reason.
- **Choice for the orchestrator to overrule:** a restore gives the width back over a `@sidebar_width` tmux.conf sets (hers sets none). A conf-set width is saved like a dragged one, so a changed line needs one save before the next reboot (README).
- **Limits:** resurrect restores only the programs of its list and `@resurrect-processes`; another pane comes back as a shell. A Claude pane resumes its own conversation only with vmConfig's entry of spec-restore story 3 (not yet merged there). The stale-mark check of the two keep scripts is a live pid, not a `restore.sh` (the reader's is stricter).
- **Verification:** the test on 950321c (the test alone) failed on the two restore checks the width causes (the sidebars 26 wide, `@sidebar_width` empty, the split panes out of place) and passed the other seven; on the merged head it is 9 ok. There `tabrail-groups-keep-test` 16, `-claude-keep-` 28, `-slot-` 33, `-dash-` 35, `-restore-` 11, `-ensure-` 3, `-split-` 15, `-panes-test` 31 ok, `cargo test` 460 + 7, and all 54 `test/*-test` one at a time on 022a7f3 with her groups hash `d42e44bd9c47` unchanged around each, every one rc 0 without a FAIL (53 ran; `tabrail-panes-menu-test` skips itself until vmConfig's pane-menu PR is merged). PR #111 was merged into the release after that: on the final head the new test and the tab, tree, group and timer click tests again, all ok. **Not run:** a real reboot with tmux-continuum, and a save of continuum's in the middle of a live restore.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap) on the diff without `_bmad-output`, one round, before any run.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the width was set after the restored sidebars had started: they shrank to 26 and grew again, which can shift split panes (blind: medium) | medium | patch | set in the pre-restore-pane-processes hook; an earlier version's hook replaced; `tabrail-claude-keep-test-hooks` pins the order |
| the restore test passes with no reader bar at all: bar and slot print the same line, `"" == ""` in the restart (gap, edge, blind: medium) | medium | patch | the line says `bar` or `slot`, the shown tab must hold the bar, the reader's id must be there |
| the new no-save-during-restore guard had no test (gap, edge, blind: medium) | medium | patch | `tabrail-groups-keep-test`: a live mark writes neither file, a dead one does not hold |
| the groups file is still rewritten during a restore (gap, blind: medium, pre-existing) | medium | patch | the guard covers the whole `save` |
| the restart check allowed a cell of movement (blind: low) | low | patch | compared exactly |
| `ids()` sorted whole lines, `join` wants the id's order (gap: low) | low | patch | `sort -k1,1` |
| the CHANGELOG `Check:` named a menu entry that does not exist and no way to see the width was saved; programs and Claude conversations overstated; the go-live left out reloading the hooks (blind, edge, gap: medium) | medium | patch | rewritten with the save script, the file to look at, Ctrl+Space `r`, what comes back as a shell |
| a failed write left `width.new.PID`; no redraw without a groups file; comments and table rows said groups only; "after a restart" ambiguous (blind, edge: low) | low | patch | all |
| a label claimed records it did not check (blind: low) | low | patch | the records are counted |
| a width tmux.conf sets is saved and wins after a changed line (blind: low) | low | document | README; above |
| the guard takes any live pid for a restore, and now holds the groups and the width saves (edge: low) | low | reject | a mark left by a restore that died, whose pid another process took, would stop both until the server restarts; the same guard as `tabrail-claude-keep`'s, a stricter one for both is a change of its own |
