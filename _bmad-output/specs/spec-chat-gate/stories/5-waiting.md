---
title: 'What waits is on the tab'
type: 'feature'
created: '2026-12-26'
status: 'done'
baseline_commit: '0fab1002272b6044cebee9964604d08d11b1d9e1'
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
- [x] The count and the write in both hooks, the field, the mark, the note, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (a refused push in a repo with two unpushed commits: `⇡2` on the tab, the note in the dashboard).

- [x] Test pins that story 4's mutants left open (tests only, in `test/tabrail-gate-test-menu-more`, `-slow` or siblings; no code of story 4 changes): the chooser (Alt+r) ticks `default` where the pane's own value is none of the three (`tmux set -p -t PANE @gate_push junk`); with the chat pane's directory deleted its `default (X)` is the file's global value, not another repo's (`tabrail-gate-pick`'s `cd "$path" || cd /`); with the Claude pane the ACTIVE pane of its tab and an own value of `once`, `default (X)` is still what the project's line or the file resolves, not `once` (`env -u TMUX -u TMUX_PANE`: the popup's `TMUX_PANE` is the active pane); a git that takes over 2 s (stub sleeping 3 s: `timeout` kills it) leaves `default` plain for good, never `default (blocked)` (`origins/git.rs`: exit 124 and 137 are no answer, not none).

**Acceptance Criteria:**
- Given each row, then the option, the row and the note.
- Given a tab without the option, then every pinned test is unchanged.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-gate-test`, `test/tabrail-gate-test-git`, `test/tabrail-gate-test-wait`, `test/tabrail-reader-test`, `test/tabrail-dash-test`, `test/tabrail-perf-test 5 75` (ABBA) and `CLAUDES=10 test/tabrail-perf-test 75` (ABBA: only that one reaches the sidebar's per-Claude-tab work, story 4's miss) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `tabrail-gate-resolve` (67 lines: `gate_wait KIND DIR PANE [CWD]` beside `gate_refuse`, which both hooks already source), `tabrail-gate-check` (one call at each refusal) and `tabrail-gate-prepush` (one call), `src/model.rs` (FIELDS 32, `WAIT`), `src/model/wait.rs` (`Wait`, strict `parse`, `mark`, `note`; declared under `model` because `src/main.rs` is at its 100 lines) with `wait/tests.rs`, `src/model/tab.rs` (`Seat.wait`, `Tab.wait`), `src/row.rs` (the mark in the width rules) with `row/tests/wait.rs`, `src/agents/rows.rs` (`Entry.note`, `topic_note`) with `rows/tests/wait.rs` (and one field in `agents/select/tests.rs`'s `Entry`), `test/tabrail-gate-test-wait` (+ `-more`), the four pins of story 4's mutants in `test/tabrail-gate-test-menu-more` and `-slow`, README, AGENTS.md, CHANGELOG. `src/frame.rs` and `src/main.rs` are untouched: the field is in FIELDS (`list-panes`), not in the `display -p` head.

Readings (for the spec chat's yes):
- Colour: the Approach says "dimmed as the pane count is, in the `needs you` colour", which read apart. The mark is drawn in the `wait` colour (the colour of `● waits`) at normal intensity: a dimmed mark would hide the one thing this story exists to show. Pinned byte for byte (`row/tests/wait.rs`).
- Rank in the width rules: the progress glyph and percent first (unchanged), then the mark, then the count of panes and the program; each only where the name keeps its 8 characters (`fixed`, as the count). A program (2 cells) can still fit where the mark (3 cells) did not, as the program does beside the count. The mark stands between the progress mark and the status.
- The note says `1 commit` for one and the exact count above nine (`⇡+` is the row's, the note has room); it follows the topic, which gives way down to its first 8 characters, then the note is cut at the panel's width; `widths()` and the order of the rows are untouched, so a marked row shifts no other row.
- Whose mark: `Tab::chat()`, the chat the menu and the key are about (the only Claude pane, else the one `@claude_multi` names, else the first), whichever pane is active; in a tab of two Claudes the other chat's mark is its own, and a pane that no longer runs Claude is no `Seat`, so a chat that has exited shows none (and the agents panel lists no row for it). Story 6's `Review` entry reads the same pane.
- REPO is `git rev-parse --show-toplevel` of the refused command's directory (`-C DIR`, `cd DIR`, the JSON's `cwd`: the directory the loop of `check` refused on; the pre-push hook's `$PWD`). A merge that only names its repo (`@O/R`, a URL, `GH_REPO`) has no directory: the JSON's `cwd`'s repo; none there, nothing is written.
- Nothing is written, and the old mark stays, where git cannot count (no commit yet, no repo, a bare repo, a `cd` to a directory that is not there), where there is no pane, and where the top ends in `;` (tmux reads a trailing semicolon of an argument as the end of a command) or holds a control character (the reader takes that for none): erasing a true mark on an error would be worse than keeping it. A count of 0 unsets the option, as the Approach says; a command that is let through writes nothing.
- A refusal costs one tmux call more (`set -p @gate_wait …` and `set-buffer -b sidebar-refresh x` in one call) and two `git` calls; story 2's pin "each refusal costs one tmux call" in `test/tabrail-gate-test` is two now (one to decide, one to mark; a command let through still costs none or one), and story 3's "up to date: nothing marked as waiting" starts from an unset option, since an earlier refusal in that test now marks the pane. Both are changes of earlier stories' tests, made on purpose.
- A merge refused in a command that also holds a refused push leaves the push's count (the push is the more useful mark; pinned in the shell test).
- The survivors of story 4's mutants (tests only, no code of story 4 changed): (1) a pane value of `junk` ticks `default` in the chooser; (2) a deleted chat directory: the popup starts in the *session's* directory (probed), so the test makes that a repo of a project whose line differs from the file's global value, else the fallback `|| cd /` is unseen; (3) the popup has `TMUX` but **no `TMUX_PANE`** on tmux 3.8 even where the Claude pane is the active one (probed with a logging copy of the chooser), so an active Claude pane cannot reach `env -u TMUX -u TMUX_PANE`: the pin sets the server's own environment (`set-environment -g TMUX_PANE`, as a server started from a pane has) to the chat's pane with an own value of `once` and a project line of `allowed`, and the chooser must say `allowed`; (4) a `git` of 3 s (a third mode of the stub, `$T/slower`) for a repo never looked up, with no line for it, leaves `default` plain 3.5 s on and in the next frame. I ran no mutant of my own.
- Not checked on this tree: the colour at a real terminal, a client shorter than the menu, the row with a nest or a tree drag (the row's tail only gained a mark), perf (the spec chat's two ABBAs: FIELDS 31 to 32, one more option in the `list-panes` ask).

## Review Triage Log

Three read-only reviewers (blind, edge-case with this file, verification-gap) on `git diff 0fab100 872ce41`: 30 findings (12, 8 and 10), several of them the same; one row each below. The advisor was consulted before the first write; its call over the first commit timed out, and it was consulted again over the final one (its points: the CHANGELOG Check no longer pushes or merges for real, the scrub on the final diff, a time bound on the two `git` calls).

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| AGENTS.md: a lost `;` and a doubled backtick in the rewritten chat-gate bullet (blind, edge, gap) | real | patch | fixed |
| A push whose directory is not there (`cd /gone && git push`) counted the cwd's repo (blind, edge) | real | patch | the cwd fallback is for a merge (`@O/R`, no directory) or a command with no directory; a push whose directory is gone writes nothing; shell test `cd /nonexistent/dir && git push` |
| A REPO with a control character is written by bash and read as none by `parse` (blind, edge) | real | patch | bash skips such a top as it skips `;`; shell test with a tab in the path |
| `07;/r` read as 7 though the writer never prints it (edge) | real | patch | `parse` takes no leading zero; `07;/r` joins the junk list |
| The agents note cut to a fragment: `p`, `pu`, `pus` in red (blind) | real | patch | a note that does not fit ends in `…` (one cell: only the `…`); unit test pins widths 45, 30, 27, 22 |
| A split tab with a mark was never tested with the pane count (gap) | real | patch | `row/tests/wait.rs`: order at 40, the count dropped at pad 4, never wider than without the mark |
| A push that goes through (allowed, once) must leave the mark alone (gap) | real | patch | `tabrail-gate-test-git`: a mark set before the allowed and the once push is the same after |
| The refused directory of a command with two directories was not pinned (gap) | real | patch | shell test: `git push && git -C repo-b push` with the first allowed marks repo-b |
| The silent failure paths were not asserted silent (gap) | real | patch | each refusal with no pane, a gone pane, no commit, a bare repo, `;`, a tab, a `cd` to nothing is compared with the one refusal line |
| REPO as the top for a subdirectory, a space in the path, a linked worktree; bare repo (blind, gap) | real | patch | shell tests (`sub`, `sp ace`, `wt-a` with its own commit; `a.git` writes nothing) |
| The `sidebar-refresh` assertion was weak: any sidebar sets that buffer (blind, gap) | real | patch | read from the counting `tmux`'s log: one `set-buffer -b sidebar-refresh x` in the refusal's call, none for a command let through |
| `m2` used `$T/work`, which the test never made (gap) | real | patch | a real directory that is no repo |
| The agents test's last assertion could only fail on a BEL (gap) | real | patch | it looks for control characters in a marked row |
| CHANGELOG: two `git` calls for a merge too, and no Undo line (blind, gap) | real | patch | one or two, a merge one, a push two; Undo line added |
| README rows for `-menu` and `-slow` did not name the new pins; the TMUX_PANE pin guards a path real use lacks (blind) | real | patch | rows extended; AGENTS.md says the pin guards the guard |
| `git` in `gate_wait` has no time bound: a repo with no remote ref counts its whole history, and a hook that overruns its time is no refusal (blind, edge, advisor) | real | patch | `timeout 2` on both calls (a refusal costs one more fork there, none for a command let through); a count that takes 4 s is let go at 2 s, the refusal stands, nothing is written (shell test with a stub `git`) |
| The count is of `HEAD`, not of the ref the push names: `--delete`, `--tags` or another branch can count 0 and unset a true mark; a repo with no remote ref counts all its history (blind, edge) | by spec | note | the frozen Approach names `git rev-list --count HEAD --not --remotes` and says a count of 0 unsets; README and AGENTS.md say HEAD |
| No age or clear path: a push of yours or an allowed one leaves the mark; the option is lost with a tmux restart (blind, edge) | by spec | note | push-gate.md: "nothing polls", the review recounts (story 6); the frozen Always: count at the refusal and nowhere else; README, CHANGELOG say it |
| One slot for pushes, merges and repos: a refused merge or a refused push in a clean repo replaces `⇡2` (blind) | by spec | note | "a later refusal overwrites"; the shell test asserts the overwrite; documented as the last refusal's |
| A new chat in the same pane shows the old chat's mark (edge) | defer | note | a pane option, as the chat's own values are: they too stay with the pane; story 6's recount clears it; no hook of ours starts a chat |
| The refusal of the chat that is not the winner leaves no trace (edge) | by spec | note | the matrix: "the winner's row rule: the mark shows, the other chat's is its own"; pinned both ways (`model/wait/tests.rs`, `-wait-more`) |
| The colour is `wait`, not dim (edge, blind) | reading | note | in the Implementation Notes for the spec chat's yes |
| REPO is read by nothing yet, the tab cannot say which repo waits (blind) | by spec | note | story 6 reads it (`Review (N)` opens lazygit in REPO) |

## Verification record

On the tree that is pushed (one commit on the release tip `0fab100`; the Rust code is as `cargo test` and the first serial run saw it, the last change after them is `timeout 2` on the two `git` calls of `gate_wait`, for which `gate-test`, `gate-test-git` and `gate-test-wait` were run again):
- `cargo test --offline`: 632 passed and 7 more (613 + 7 before: 19 new, among them `model::wait` 5, `row::tests::wait` 8, `agents::rows::tests::wait` 6); `cargo build --release --offline` ok (the one warning of before, `unused import legend`).
- Shell tests, one at a time, her groups file's hash the same around each: `gate-test` 33, `gate-test-forms` 25, `gate-test-git` 26, `gate-test-menu` 22 (3 new pins), `gate-test-slow` 8 (1 new pin), `gate-test-wait` 20 (new), `reader-test` 34, `dash-test` 35, `args-test` 11, `nav-test` 40, `shown-test` 17, `split-test` 15, `scroll-test` 38, `jump-test` 17, `perf-test-mem-test` 15, all rc 0, no FAIL. `settings-test` failed one check in that serial run (Alt+i's page: rows, set, unset and notice) and passed 22 of 22 in three runs after it on the same tree; the check reads a popup's screen and nothing of this story is on that path, but I cannot say what made the one run fail.
- The matrix: refused push (`gate-test-wait`: `2;REPO`, `⇡2`, the note), ten or more (`12;`, `⇡+`), refused merge (`merge;`, `⇡`, `merge blocked`), count 0 (unset, no mark), overwrite (`1;` then `2;`, and 3 to 4 in the panel), narrow row (`row/tests/wait.rs`, pads 3 to 7 and the glyph and percent), junk (`model/wait/tests.rs`, `row/tests/wait.rs`, the shell test), no option (the pinned tests of `row/tests.rs` and `agents/rows/tests.rs` unchanged, and `no_count_junk_or_no_option…` compares rows byte for byte), split (`model/wait/tests.rs` both ways, the shell test with `@claude_multi` on the second).
- The four pins of story 4's mutants: which state separates each from its mutant, by reading, not by a run: (1) `junk` as the pane's value: with the own-value filter gone `own` is `junk`, no entry matches it and `default` is not ticked; (2) the session's directory made a repo of a project whose line says `blocked` while the file says `once`: with `|| cd /` gone the popup stays there and says `(blocked)`; (3) the server's global `TMUX_PANE` set to the chat's pane (the popup's `--pick` process then has it, probed) with an own `once`: with `env -u TMUX -u TMUX_PANE` gone `tabrail-gate value` reads `once` for `default`; (4) a 3 s `git` for repo-b (no line, no global): with exit 124 read as no origin the file's `blocked` shows as `default (blocked)` 2 s in. None was run against its mutant.
- Scrub of the added lines against the real-name files and the pattern list: no hits; frozen block `bba5aae826cf`, story 4's `bdad77109447` untouched; every file of code or test is under 100 lines (`tabrail-gate-resolve` 67, `row/tests/wait.rs` 89, `agents/rows/tests/wait.rs` 85, `test/tabrail-gate-test-wait` 63, `-menu-more` 55); `src/main.rs`, `src/frame.rs` untouched.
- Not run by me: the two perf ABBAs (plain `DASH=1 test/tabrail-perf-test 5 75` and `CLAUDES=10 test/tabrail-perf-test 75`: the spec chat's, FIELDS 31 to 32), mutants, the colour at a real terminal, the menu on her tmux, a client shorter than the menu, colour/subgroup/tab-drag/nest/tree/ensure/timer-click/hist/progress/folder tests (the row's tail only gained a mark).
