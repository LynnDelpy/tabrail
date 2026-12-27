---
title: 'What waits is on the tab'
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

**Problem:** a refused push leaves no trace Lynn sees: the chat prints its refusal into a tab she is not looking at (SPEC CAP-6).

**Approach:** at a refusal, `tabrail-gate` (story 2's hook and story 3's pre-push hook) counts `git rev-list --count HEAD --not --remotes` in the repo of the command (`-C DIR` or `cd DIR` where the parse finds one, else the JSON's `cwd`; the pre-push hook is in it) and writes `@gate_wait` as `COUNT;REPO` on the chat's pane, then `sidebar-refresh`; a merge refusal writes `merge;REPO` (a mark without a count). The sidebar reads the option through the frame's one `list-panes` ask, one more field kept on the `Tab` (the pane that runs Claude; strict parse as `@progress`: junk is none), and `row.rs` draws a mark and the count (`⇡2`, `⇡+` from ten, `⇡` for a merge) in front of the status in its width rules, only where the name keeps 8 characters, dimmed as the pane count is, in the `needs you` colour. The agents panel (`agents/rows.rs`) gives that agent's row the note `push blocked, 2 commits` (`merge blocked`). Rows stay one line. A tab with no option adds not a byte.

## Boundaries & Constraints

**Always:**
- Count at the refusal and nowhere else in this story (the review's recount is story 6); a later refusal overwrites; a count of 0 unsets the option.
- No tmux call per redraw; one more field only. The Claude state machine (`@claude*`, spec-claude-stale-state) is untouched: the mark is its own thing.
- A tab with no `@gate_wait` draws and lists byte for byte as before (the pinned tests in `row/tests.rs`, `agents/rows/tests.rs`).
- Files under 100 lines; unit tests beside the modules; `test/tabrail-gate-test-wait` end to end (a blocked push in a scratch repo through the hook, then the sidebar's row and the agents panel read from the throwaway server); README, AGENTS.md (the option, the mark), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** poll a repo; read a repo from the sidebar; draw a second line under a tab.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Refused push | 2 commits wait | `@gate_wait` `2;REPO`, the row `⇡2`, the note `push blocked, 2 commits` | N/A |
| Ten or more | 12 commits | `⇡+` | N/A |
| Refused merge | `gh pr merge 5` | `⇡`, the note `merge blocked` | N/A |
| Count 0 | nothing waits | option unset, no mark | N/A |
| Overwrite | a second refusal, 3 commits | `3;REPO` | N/A |
| Narrow row | the name would drop below 8 characters | no mark (the note stays) | N/A |
| Junk | the option reads `x` | none | N/A |
| No option | a tab that never had one | byte for byte as before | N/A |
| Split | two Claudes, one refused | the winner's row rule: the mark shows, the other chat's is its own | N/A |

</frozen-after-approval>

## Code Map

- Story 2's `tabrail-gate` and story 3's `tabrail-gate-hooks/pre-push`, `src/model.rs` (`FIELDS`, `tabs()`, `Tab`), `src/frame.rs` (`HEAD` and its assert), `src/progress.rs` and `src/row.rs` (`progress::mark`, the width rules, the pane-count mark `▥N`), `src/agents/rows.rs` (the note), AGENTS.md's progress and split-tab pitfalls.
- Tests: `src/row/tests.rs`, `src/model/tests.rs`, `src/agents/rows/tests.rs`, `test/tabrail-gate-test-wait`.

## Tasks & Acceptance

**Execution:**
- [ ] The count and the write in both hooks, the field, the mark, the note, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (a refused push in a repo with two unpushed commits: `⇡2` on the tab, the note in the dashboard).

- [ ] Test pins that story 4's mutants left open (tests only, in `test/tabrail-gate-test-menu-more`, `-slow` or siblings; no code of story 4 changes): the chooser (Alt+r) ticks `default` where the pane's own value is none of the three (`tmux set -p -t PANE @gate_push junk`); with the chat pane's directory deleted its `default (X)` is the file's global value, not another repo's (`tabrail-gate-pick`'s `cd "$path" || cd /`); with the Claude pane the ACTIVE pane of its tab and an own value of `once`, `default (X)` is still what the project's line or the file resolves, not `once` (`env -u TMUX -u TMUX_PANE`: the popup's `TMUX_PANE` is the active pane); a git that takes over 2 s (stub sleeping 3 s: `timeout` kills it) leaves `default` plain for good, never `default (blocked)` (`origins/git.rs`: exit 124 and 137 are no answer, not none).

**Acceptance Criteria:**
- Given each row, then the option, the row and the note.
- Given a tab without the option, then every pinned test is unchanged.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-gate-test`, `test/tabrail-gate-test-git`, `test/tabrail-gate-test-wait`, `test/tabrail-reader-test`, `test/tabrail-dash-test`, `test/tabrail-perf-test 5 75` (ABBA) and `CLAUDES=10 test/tabrail-perf-test 75` (ABBA: only that one reaches the sidebar's per-Claude-tab work, story 4's miss) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
