---
title: 'Review and push in lazygit'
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

**Problem:** the mark says commits wait (story 5) but Lynn has to find the repo and a shell herself (SPEC CAP-7).

**Approach:** a tab whose chat has `@gate_wait` gets the menu entry `Review (N)` (and the story 4 key does it for the current tab when it has the mark): `tabrail-gate review PANE CLIENT` reads `COUNT;REPO`, opens `display-popup -c CLIENT -B -E` in REPO running `lazygit -p REPO` under `env -u CLAUDECODE` (her push goes through the pre-push hook as hers), and when the popup closes counts `git rev-list --count HEAD --not --remotes` again in REPO: 0 unsets `@gate_wait`, more updates the count, both then `sidebar-refresh`. A REPO that is gone unsets the option and says so in a tmux message. The `Review` row off (story 1) or `lazygit` not on PATH: no entry, the page says `needs lazygit`. In the dashboard's agents panel the key `r` on the selected row that has a mark starts the same review (the panel asks tmux to run it as `tabrail-dash-go` is asked, with the client the page is shown on); Enter and a click switch to the tab as before, and no other key of the page pushes, merges or reviews (the one exception to spec-dashboard's non-goal: README's dashboard paragraph says so).

## Boundaries & Constraints

**Always:**
- The popup's environment has no `CLAUDECODE`, whatever tmux's own has; no `lazygit` in Claude's reach: tabrail starts it, never a chat.
- The recount is the only place this story reads a repo; nothing polls; a tab with no mark has no entry (the menu is byte for byte as before).
- `tabrail-gate` stays under 100 lines per file: `review` is its own script or sibling.
- Files under 100 lines; tests with a fake `lazygit` on PATH in a folder of its own (one pushes to the local bare remote, one does not), never the real one; `test/tabrail-gate-test-review`; README, AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** push on Lynn's behalf; run lazygit without a client to show it; a real remote.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Marked tab | `@gate_wait` `2;REPO` | the menu entry `Review (2)` | N/A |
| Open | the entry | a popup with lazygit in REPO, `CLAUDECODE` unset in it | N/A |
| She pushes | the fake lazygit pushes, then exits | the count is 0, option unset, mark gone | N/A |
| She does not | exits with the commits still there | the count stays, the mark stays | N/A |
| Partly | pushes one of 2 | `1;REPO` | N/A |
| Her push, the gate | blocked chat, the fake runs `git push` under the popup's env | goes through (no `CLAUDECODE`); the same push as the chat is refused | N/A |
| Repo gone | REPO deleted | option unset, a message | N/A |
| No lazygit | not on PATH | no entry | N/A |
| No mark | an unmarked tab | no entry, the menu as before; `r` on its agents row does nothing | N/A |
| Dashboard | `r` on a marked agents row | the same popup on the client showing the dashboard | no client: a message |
| Merge mark | `merge;REPO` | `Review` opens lazygit in REPO too; the count is of commits only | N/A |

</frozen-after-approval>

## Code Map

- Story 4's `menu/chat.rs` and key, story 5's `@gate_wait`, `tabrail-name` and `tabrail-move` (`display-popup -c "$client" -B -E`), `tabrail-gate` from story 2, lazygit's `-p`, AGENTS.md's popup and `-b` pitfalls (`run-shell` holds tmux's queue: the popup is started with `-b`).
- Tests: `test/tabrail-gate-test-review`, `src/menu/tests` for the entry, `src/agents` (`select.rs`, its keys and tests) and `test/tabrail-dash-test` for `r`.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-gate review`, the menu entry, the key's branch and `r` in the agents panel, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (a marked tab: `Review`, push in lazygit, close it, the mark goes).

- [ ] Test pin that story 5's one surviving mutant left open (tests only, `test/tabrail-gate-test-wait`): a refused merge run from a subdirectory of the repo (`cd sub && gh pr merge 5`, or the JSON's cwd) writes `merge;TOP` with the repo's top, not the subdirectory (`tabrail-gate-resolve`'s `v="merge;$top"`; the tests ran every merge in the top itself).
- [ ] A fix of story 2's parser that the automated security review of story 5's push found (`tabrail-gate-forms`, one line and its test; nothing else of that file changes): at the depth bound (`GATE_DEPTH < 4`) only a PUSH is noted, so a `gh pr merge` nested deeper passes while a push there is refused. Note the MERGE there too, twice (as the review suggests: two merges are never spent as a `once`, so a once stays and the command is refused, `blocked` refuses, `allowed` passes), and pin it in `test/tabrail-gate-test-forms` with a merge five `bash -c` levels deep for the three values. The review's two other points (a conditional, piped or backgrounded `cd` replaces the directory the parser follows; an unclosed quote in `bash -c` text is split without quote rules) stay known limits of a speed bump (README says so; a push the parser misses is caught by the git side).

**Readings of the spec chat (2026-12-27, after story 5; not frozen text):**
- "The story 4 key does it" means the Alt+r chooser gets a ninth choice, `Review (N)` (key 9), on a tab whose chat has the mark: no new Alt key (Alt+r is the last free one). The right-click menu's entry is `Review (N)` after the gate's eight, with the story 4 rule that a menu taller than the terminal is refused: a marked tab's menu is one line taller, so the window needs one more row than story 4's `TALL` (22) for it, and the entry is left out below that.
- Whether `lazygit` is on PATH is asked of the file system at most once a minute per sidebar (and at no frame's cost: no fork, no scan per frame), as story 4's origin lookup was moved off the frame; a unit test counts the asks over several frames.
- The popup call must be probed on this tmux (does `display-popup -E` from a `run-shell -b` return when the popup closes, or at once?): the recount comes after the program ends, whichever way tmux does it; write the answer in AGENTS.md's popup pitfall.
- The perf test's Claude tabs carry no `@gate_wait`; the review's ABBA is `CLAUDES=10` with a mark on those panes as well (add `GATEWAIT=1` to `test/tabrail-perf-test-claude`: `tmux set -p @gate_wait '2;REPO'` on each), next to the plain one.

**Acceptance Criteria:**
- Given each row, then the popup's command line and environment (read from the fake), the option and the remote's refs.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-gate-test`, `test/tabrail-gate-test-git`, `test/tabrail-gate-test-review`, `test/tabrail-reader-test`, `test/tabrail-dash-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
