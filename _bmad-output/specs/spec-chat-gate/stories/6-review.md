---
title: 'Review and push in lazygit'
type: 'feature'
created: '2026-12-26'
status: 'done'
baseline_commit: '144c5f4fa42491ae33ad840fdf4748b9eafecba6'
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
- [x] `tabrail-gate review`, the menu entry, the key's branch and `r` in the agents panel, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (a marked tab: `Review`, push in lazygit, close it, the mark goes).

- [x] Test pin that story 5's one surviving mutant left open (tests only, `test/tabrail-gate-test-wait`): a refused merge run from a subdirectory of the repo (`cd sub && gh pr merge 5`, or the JSON's cwd) writes `merge;TOP` with the repo's top, not the subdirectory (`tabrail-gate-resolve`'s `v="merge;$top"`; the tests ran every merge in the top itself).
- [x] A fix of story 2's parser that the automated security review of story 5's push found (`tabrail-gate-forms`, one line and its test; nothing else of that file changes): at the depth bound (`GATE_DEPTH < 4`) only a PUSH is noted, so a `gh pr merge` nested deeper passes while a push there is refused. Note the MERGE there too, twice (as the review suggests: two merges are never spent as a `once`, so a once stays and the command is refused, `blocked` refuses, `allowed` passes), and pin it in `test/tabrail-gate-test-forms` with a merge five `bash -c` levels deep for the three values. The review's two other points (a conditional, piped or backgrounded `cd` replaces the directory the parser follows; an unclosed quote in `bash -c` text is split without quote rules) stay known limits of a speed bump (README says so; a push the parser misses is caught by the git side).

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

## Implementation Notes

Files: `tabrail-gate-review` (new, sourced by `tabrail-gate`'s `review` case: `gate_review`, `review_mark`, `review_ready`, `review_gone`, `review_msg`; 57 lines), `tabrail-gate` (the case and the usage line), `tabrail-gate-pick` (the ninth choice), `tabrail-gate-self` (a chat's `tabrail-gate review` is refused), `tabrail-gate-forms` (the depth bound, one line), `src/menu/chat/review.rs` (`Chat`, `review_on`, `review_entry`) and `chat/lazygit.rs` (the PATH answer kept a minute), `src/menu/chat.rs` and `src/menu.rs` (`Chat` for the item map, `Lazygit` beside `Origins`), `src/agents/select/review.rs` (`r`), `src/agents/select.rs`, `src/agents/rows.rs` (`Entry.review`), `src/agents.rs` (the panel's own pane to `input`), `src/settings.rs` (`env` is `pub(crate)`: `find_on`), `test/tabrail-perf-test-claude` (`GATEWAIT=1`), the tests below, README, AGENTS.md, CHANGELOG.

Readings (for the spec chat's yes):
- The probe the spec chat asked for (tmux 3.8, a throwaway server with an attached client): `display-popup -E` run from a `run-shell -b` script **returns when the popup closes** (the next line ran 2 ms after the program's end), so the recount is in the script that opened the popup, after the call, and not in the popup's own command (a detached client then still recounts). A second `display-popup` on a client that has one opens nothing and **returns 0 at once**: Alt+r's chooser cannot start the review from inside its own popup, so its pick writes a word to a temp file (`tabrail-gate-pick --pick PANE FILE LABEL`) and the call that opened the chooser, which returns when it closes, runs `tabrail-gate review`. A `run-shell` asked through the hub has the **control client's** `#{client_name}` (`client-N`, control mode, no screen), so the agents panel passes an empty client and `#{window_id}` of its own pane, and the script takes the terminal that shows that window, the last active, as `tabrail-name` does; none: a message and nothing opens (all three in AGENTS.md's popup pitfall).
- The key's ninth choice is `Review (N)` with key 9; a merge's mark has no count, so its label (menu, chooser) is `Review`. The right-click entry is one line after the gate's eight with no separator of its own, so a marked tab's menu needs **23** rows (`TALL_REVIEW` = `TALL` + 1), as the spec chat read it; a separator before it would make it 24, if the look wants one. At 22 the eight stay and the Review entry is left out; at 21 nothing, as before (pinned at 21, 22, 23 in `menu/chat/tests/review.rs`).
- Whether `lazygit` is on PATH: `Lazygit::on(now)` asks `find_on` (stats along PATH, no fork) at most once a minute, and only while a tab has a mark and the `review` row is not off, so an unmarked menu never asks (a unit test counts one ask over thirty frames, none for no mark and none for `review off`, a second after a minute). It runs on the frame, as a handful of `stat`s once a minute; a thread as for the origin was not worth a channel for that.
- After the popup the recount is `gate_wait push REPO PANE` (the one function story 5 wrote: bounded by `timeout`, one tmux call with the refresh, 0 unsets): a merge's mark therefore becomes the count of commits (or goes at 0): the matrix row "the count is of commits only" read as that the review recounts commits whatever the mark was. A review that recounts nothing (git gives no answer in 2 s, no pane) leaves the mark.
- "No lazygit in Claude's reach": a chat's own `tabrail-gate review` would open lazygit, without `CLAUDECODE`, on the terminal she is typing in, so `check` refuses it as it refuses `set` and `project` (`tabrail-gate-self`; the refusal's line is the one of those, "changing the gate is left to the user", for lack of a text of its own; pinned in `test/tabrail-gate-test-deep` with options, paths, wrappers and a shell). Review's own environment is not tested for `CLAUDECODE`: the server's may have it (the test's does), and `env -u CLAUDECODE` in the popup is what makes her push hers.
- `-d REPO` of the popup is a format, so a `#` in the path is doubled; the words after the options are the program's argv, so a path with a space needs no quoting (pinned with `sp #ace`).
- The agents panel's `r` is asked at most once a second (a held key) and, like Enter, is not for the panel while a move is pending (`→ r` must not review here: it goes on to the panel it moves to);  the panel's `Entry.review` is `Tab::chat()`'s pane where there is a mark, as `Entry.pane` is empty for a tab of one pane.
- The `review` row off or no lazygit: the menu and the chooser have no entry; `tabrail-gate review` (also from `r`) says so on the client with status 0 and starts nothing. No script here ever exits with a status for what is only not so (`run-shell -b` would show it in a pane).
- The pins of the depth fix are in `test/tabrail-gate-test-deep`, sourced by `test/tabrail-gate-test`, not in `-forms` as the task says: the `once` case needs a pane to spend it on, which `-forms` (no tmux server) does not have; the three values are set on the chat's pane there.
- The depth fix of story 2's parser (`tabrail-gate-forms`, the one line): at the bound a merge is noted twice beside the push, so a `once` stays and `blocked` refuses; the price is that any text that deep is also two merges, so with the merge blocked and the push allowed a deep `bash -c 'echo hi'` that names `push` or `merge` is refused (a false refusal of text is allowed). Pinned with five levels, push allowed, merge blocked, once and allowed (`test/tabrail-gate-test-deep`; without the fix the same JSON exits 0, probed on a scratch copy of the old file). The review's other two points (a conditional, piped or backgrounded `cd`, an unclosed quote in `bash -c` text) are in README's list of what the gate does not see.
- Story 5's survivor: a refused merge from a subdirectory (`cd sub && gh pr merge 5`, and the JSON's cwd there) writes `merge;TOP` (`test/tabrail-gate-test-wait-more`).
- Earlier files touched: `test/tabrail-gate-test` (one `source` of the new `-deep`), `test/tabrail-gate-test-wait-more` (the survivor pin), `src/menu/chat/tests.rs` and `tests/label.rs` (the map holds `Chat` now; `menus()` joins the two parts), `src/agents/select/tests.rs` (`Entry.review`). Nothing of story 1 to 5's behaviour changed but the depth line and the self check.
- The fake lazygit (`test/tabrail-gate-test-review`): first on the *server's* PATH, which the test checks through `run-shell` and stops if it finds another (a distribution's is in `/usr/bin` beside bash and tmux, so a PATH cannot be trimmed of it: the "no lazygit" case gives the script a PATH of one folder with a link to tmux); the server has `CLAUDECODE=1` and the git hook's three pairs in its environment (the lib unsets them in the test's own shell), so the popup's push passes only because of `env -u CLAUDECODE` (probed: a popup inherits the global one) and the chat's own push, with the same pairs, is refused.
- Not checked on this tree: the colour and the popup on a real terminal with a real lazygit, a client shorter than 24 rows with a real right click (the height rule is unit-tested), the review's cost on the frame (the spec chat's CLAUDES=10 ABBA with `GATEWAIT=1`: the entry needs lazygit on PATH there too).
- No client: the script says so as a message on the last active terminal client (not a control client), where the dashboard names a window that no client shows, or no client and no window are named; nothing opens. A message's text is a tmux format, so `#` and `%` of a repo's path are doubled (a repo named `#(…)` runs nothing: pinned). A mark whose path ends in `;` is no mark for the review (`review_mark`: it would end the popup's command in tmux's argument list and start a shell, with the server's `CLAUDECODE`, instead of lazygit; `gate_wait` never writes one, only a hand does; pinned).

## Review Triage Log

Three reviewers (blind 17 findings, verification-gap 7, edge-case 8 and 2 claims) and the automated security review of the local commit; one row each.

| Finding | Verdict | Route | Evidence |
|---|---|---|---|
| Blind 1: the recount after the popup overwrites a newer mark (the chat refused in another repo while lazygit was open; one slot) | medium | patch | `gate_review` takes the repo before the popup and, after it, re-reads the mark and returns unless it still names that repo; `gate-test-review-more`: a fake that sets another mark while open, the mark is still that one afterwards |
| Blind 2: a merge's mark goes after a review with nothing unpushed, though lazygit cannot merge | low | patch (docs) | the matrix says the count is of commits only; kept and said in the CHANGELOG (`the merge is yours elsewhere`) and put to the spec chat as a reading |
| Blind 3: the bash and the Rust readers of `@gate_wait` are not pinned to agree (a count above u64, C1 controls) | medium | patch | bash takes at most 19 digits; `gate-test-review-more` sets the values of `model/wait/tests.rs` and compares `--label`; C1 characters depend on the locale `run-shell` has (`[[:cntrl:]]`) and a path ending in `;` is refused by the review on purpose: both stay differences |
| Blind 4: README's Files table is stale (chooser row, the new files, `-deep`, `GATEWAIT`) | low | patch | rows added for `menu/chat/review.rs`, `lazygit.rs`, `agents/select/review.rs`, `keys.rs`, `tabrail-gate-review`; the chooser row names the ninth choice; the `gate-test` row names `-deep`; the perf row and the header of `tabrail-perf-test` name `GATEWAIT` |
| Blind 5: AGENTS.md and the CHANGELOG still say nothing but the next refusal clears the mark | low | patch | both reworded (the review's recount) |
| Blind 6: Alt+r's choice file is in /tmp, has no trap, and a failed `mktemp` leaves an empty path | low | patch | `trap … EXIT`, and no ninth choice where there is no file to leave a word in |
| Blind 7: new tests chain several conditions in `check` | low | patch | three converted to `checkp` |
| Blind 8: the one-second debounce of `r` is untested and undocumented | medium | patch | `Select::key` is a function of key, rows, pane and time (`select/keys.rs`): unit tests for the debounce (0, 200, 900, 999, 1000 ms), no mark, a key behind a move; README says once a second |
| Blind 9: the self-refusal is narrower than `tabrail starts it, never a chat` (`tabrail-gate-pick`, `tmux run-shell`, `display-popup`) | low | patch (docs) | README says they pass it, as they pass `set`: a speed bump |
| Blind 10: the lazygit probe is a `stat` per PATH folder on the frame thread | low | noted | once a minute and only while a tab is marked; AGENTS.md says it is the one lookup of the menu not on a thread; a dead mount in PATH would stall that frame once a minute (the spec chat asked for once a minute, no fork) |
| Blind 11: the probe is not gated by `menu off` | low | patch | `review_on` checks `menu` first; unit test: no ask for `menu off` |
| Blind 12: the sidebar and the script can disagree about lazygit (two PATHs) | low | noted | README says so; both are the tmux server's environment unless a process changed its own |
| Blind 13: the CHANGELOG Check pushes with `P` in a repo with no upstream | low | patch | `if lazygit asks for an upstream, give it origin main` |
| Blind 14: `r` is undiscoverable (no legend, the note has no hint) | low | noted | the note's text is story 5's and pinned; a hint is a look question for the spec chat |
| Blind 15: `Entry.review` is `pub` | low | patch | `pub(super)` |
| Blind 16: `the page only looks, with one exception` is false (the CI panel's `r`/`c`, the connections panel's `u`/`d`) | low | patch | both sentences say `does not act on a repo` and `no other key of the page pushes, merges or reviews` |
| Blind 17: the spec's test list (`tabrail-dash-test`, `src/menu/tests`) was not followed | low | noted | `dash-test` is run (35); the entry's tests are in `menu/chat/tests/review.rs`, and `r` in a real dashboard in `gate-test-review-more`, which has the fake lazygit |
| Gap 1: Alt+r on a marked chat: Esc and another pick starting the review is unpinned | medium | patch | `gate-test-review`: Esc and key 1 leave the fake's run count as it was and the pick sets `@gate_push` |
| Gap 2: the `→ r` guard is tested as a predicate only | medium | patch | `Select::key` seam and `a_key_typed_behind_a_move_is_not_for_the_row_and_the_first_move_stands` |
| Gap 3: the once-a-second throttle of `r` has no test | low | patch | same seam, `a_second_r_within_a_second_is_dropped_and_one_after_it_is_asked` |
| Gap 4: a repo removed while the popup is open is untested | medium | patch | fake mode `gone`; the mark goes |
| Gap 5: the real `Lazygit::new()` look is never exercised negatively | low | patch | `Lazygit::on_path(text)`; a test with a temp folder: none, no execute bit, executable, another name |
| Gap 6: `the last active terminal` is tested with one client | low | noted | needs a second outer client in the harness (a leak to clean on failure); `sort -rn` on `client_activity`, as `tabrail-name` |
| Gap 7: `GATEWAIT=1` is checked only by `bash -n` | low | patch | `claudes` warns on stderr where no lazygit is on PATH or the mark did not land |
| Edge 1: the recount overwrites a newer mark | medium | patch | as Blind 1 |
| Edge 2: the recount inherits `gate_wait`'s 2 s bounds: a slow repo leaves the mark with no word | low | noted | `gate_wait` is silent by design (story 5); the mark stays and the next refusal or review fixes it |
| Edge 3: a failing `display-popup` writes to stderr, which lands in the panel's view mode | low | patch | `2> /dev/null` |
| Edge 4: `mktemp` fails | low | patch | as Blind 6 |
| Edge 5: a hung mount in PATH stalls the frame | low | noted | as Blind 10 |
| Edge 6: bash accepts a count or C1 characters the Rust reader rejects | low | patch | as Blind 3 |
| Edge 7: at the depth bound any text counts as two merges, so a push-only command nested five deep with the push allowed and the merge blocked is refused as a merge | low | noted | the spec chat's task is `note MERGE twice there`; a false refusal of text is allowed; the pins set the push allowed; the bound already counted any text as a push |
| Edge 8: `GATEWAIT=1` with no lazygit measures no Review entry | low | patch | as Gap 7 |
| Edge 9 (claim): the depth pin is in `-deep`, not `-forms` | low | noted | a reading above: the `once` case needs a pane |
| Edge 10 (claim): the bound notes the push too, so a nested merge with its merge allowed and its push blocked is still refused with the push's words | low | noted | existing behaviour of the bound (a push is noted for any text there); the pin sets push allowed so the merge decides |
| Automated security review 1: a repo's path in a message is a tmux format (`#(…)` runs) | medium | patch | `review_msg` doubles `#` and `%`; `gate-test-review-more`: a repo named `#(touch FILE)` that is gone, the message shows it literally and FILE does not exist |
| Automated security review 2: lazygit runs `git` in a repo whose config or hooks a chat may have written, without `CLAUDECODE` | medium | noted | a chat runs commands as the user anyway (`env -u CLAUDECODE git push` passes the gate: README says so); the review is the user's own act; README says a hook or config key the chat wrote there runs too |
| Automated security review 3: at the depth bound a nested `tabrail-gate set`, `project` or `review` passes | medium | noted | story 2's parser, and the task changes one line of it; README's list of what the gate does not see now says that text nested over four levels is not looked at for the self-change check; put to the spec chat |
| Spec chat F1: `checkp` declared `local label bad`, so a part that reads `$bad` or `$label` read checkp's own empty local and never failed (four parts: `gate-test` calls, `-pins` status, `-deep` refused, `-review-more` calls) | high | patch | `tabrail-test-lib`: the locals are `cp_label` and `cp_bad` (same line count); `tabrail-lib-test` pins that a part sees the test's own `$bad` and `$label`; the spec chat's mutant (`review` out of `tabrail-gate-self`) now fails the `-deep` pin; the three older parts hold on the same tree |
| Spec chat R9: `tabrail-gate-review` without its `[[:cntrl:]]` test passes everything | low | patch | `gate-test-review-more`'s label comparison has `2;/r\e[2J`, `merge;\a` and `2;\t` (the control-character values of `src/model/wait/tests.rs`): `--label` says none; a scratch copy of the script without the test reads all three as marks |
| Spec chat R9b: `2;/r\n` (a trailing newline) is none for the Rust reader and a mark for bash, `$(…)` dropping the newline | low | noted | hand-set only (`gate_wait` never writes a control character); the fix would be a sentinel after the format in `review_mark` (`…#{@gate_wait}|` cut off again): code, not in this push (the spec chat's call: no); the pin leaves that value out and says why |
| Spec chat P4: no `trap` in `tabrail-gate-pick`: the word file stays in `/tmp` | low | patch | `gate-test-review`: the names of `/tmp/tabrail-gate-pick.*` before Alt+r and after Esc, after a pick of 1 and after key 9 (the review closed) are the same (a leftover of another run is in both) |
| Spec chat nit: the fake lazygit waits for `go` without a limit, so a regression in R12, R13 or R15 ended by a timeout | low | patch | it waits 20 s at most, then carries on as if let go: the count checks fail |
| Spec chat R16: the control-mode filter of `review_client` | low | noted | in tmux 3.8 a control client's commands do not make it the most active, so no test can flip it; the filter stays |
| Spec chat R18 (`2> /dev/null` on `display-popup`) and P5 (the `mktemp` failure branch) | low | noted | no pin wanted |
| spec chat: 40 mutants, survivors F1 (vacuous checkp, fixed), R9, P4 (pinned), R16, R18, P5 (noted) | | | |

## Verification record

On the tree that is pushed (one commit on the release tip `144c5f4`):
- `cargo test --offline`: 648 passed and 7 more (632 + 7 before: 16 new, among them `menu::chat::tests::review` 4 and `menu::chat::lazygit` 2, `agents::select::keys` 6 and `agents::select::review` 2, `agents::rows::tests::review` 2); `cargo build --release --offline` ok (the one warning of before, `unused import legend`).
- Shell tests, one at a time, her groups file's hash the same around each, all rc 0 and no FAIL: `gate-test-review` 27 (new), `gate-test` 36 (3 new: the depth pins and the `review` refusal, in `-deep`), `gate-test-forms` 25, `gate-test-wait` 21 (1 new: the subdirectory), `gate-test-menu` 22, `gate-test-slow` 8, `gate-test-git` 26, `dash-test` 35, `reader-test` 34, `args-test` 11, `nav-test` 40, `shown-test` 17, `split-test` 15, `scroll-test` 38, `jump-test` 17, `perf-test-mem-test` 15, `settings-test` 22. Run twice on the way (before and after the review's fixes), the same numbers but the new pins.
- The matrix: marked tab (`Review (2)` in the menu file and on screen, a real right click), open (the fake's arguments `-p REPO`, its directory, its environment: no `CLAUDECODE` where the server's own has it, the git hook's pairs there), she pushes (the remote has her HEAD, the option unset, the row clean), she does not (the count stays), partly (`1;REPO`), her push against the chat's (hers goes through under the hook's wiring, the chat's own is refused and the remote is as it was), repo gone (before the popup, with a message; during it), no lazygit (the script's message and no label; the entry's absence is `menu/chat/tests/review.rs`: the look returns false, and the real look's name and PATH), no mark (no entry in its menu file or chooser, `r` does nothing), dashboard (`r` in a real Alt+v page, the popup on the client, the recount, the note gone; no client: a message), merge mark (`Review`, lazygit in REPO, the count of commits).
- The depth pin: the same JSON, five `bash -c` levels with the push allowed and the merge blocked, exits 0 on the old `tabrail-gate-forms` and 2 on the new (scratch copy of the old file, no tmux, a scratch settings file).
- Probes (tmux 3.8, throwaway servers): `display-popup -E` from a `run-shell -b` returns at the popup's close; a second popup is refused with status 0; a popup inherits the server's global `CLAUDECODE`; a `run-shell` through a control client has that client's name for `#{client_name}`.
- Scrub of the added lines (723) and of the PR text against the real-name files and the pattern list: no hits; frozen block `e1767891530d` (story 6), `bba5aae826cf` (5) and `bdad77109447` (4) untouched; every file of code or test is under 100 lines (`select/keys.rs` 100, `src/menu.rs` 100).
- The spec chat's check of the pushed head `7ea427f` (not mine): 30 shell tests one at a time, rc 0, no FAIL, the groups hash the same around each; the two perf ABBAs against `144c5f4` (the base carrying the same perf helpers): plain `DASH=1 75` base 31/84 and 30/50 ms, head 28/52 and 28/34, idle 0.70 0.70 vs 0.68 0.68, pss 54.7 on both; `CLAUDES=10 GATEWAIT=1 75` base 28/47 and 33/50, head 31/69 and 32/58, reader 41 and 49 vs 42 and 42, idle 0.72 0.70 vs 0.72 0.72, pss 54.7 vs 55.0: no regression. A real lazygit 0.67.0 on a throwaway tmux server (XDG folders in a temp): `lazygit -p` works in a plain repo and in a linked worktree; the popup `display-popup -B -E -w 90% -h 90% -d DIR env -u CLAUDECODE lazygit -p DIR` opens on a path `sp ace #S`, lazygit's working directory is right, its `/proc` environment has no `CLAUDECODE` while the server's global one has it, and the `display-popup` call returned 10 ms after `q`. 40 mutants: the 13 of Rust all killed, 27 of shell with 6 survivors (the triage log's last rows).
- The fix push (one commit on `7ea427f`, tests and the story file only, no code): `tabrail-lib-test` 11 (one new check: a part that reads the test's own `$bad` or `$label` sees it; the old `checkp` as a scratch function fails it, the new one passes), `gate-test-review` 27 with the new parts (R9's three values, the `/tmp` word file in two checks, the fake bounded to 20 s), and every test that calls `checkp`, one at a time, the groups hash `d42e44bd9c47` the same around each, all rc 0 and no FAIL, the same numbers as before: `gate-test` 36, `gate-test-forms` 25, `gate-test-git` 26, `gate-test-menu` 22, `gate-test-slow` 8, `gate-test-wait` 21, `settings-test` 22, `scroll-test` 38, `dash-backup-test` 66, `dash-ci-test` 32 (the parts of their sourced files are in these). Run once through tmux on a work tree whose `tabrail-gate-review` lacked the `[[:cntrl:]]` test (restored at once, tree clean): `gate-test-review` 26 ok and one FAIL, the label comparison, naming exactly the three new values; with the test it passes. The trap pin I did not run against a mutant (the spec chat's mutants; a safety check also refused the one-line edit that removes the trap, and I did not go round it).
- Not run by me: the two perf ABBAs (the spec chat's, above), mutants of my own, a real lazygit on a real terminal (the spec chat's run in a popup on a throwaway server is above), the popup's look (size 90%), a menu on a client of 22 or 23 rows with a real right click (the rule is unit-tested), two attached terminals, colour/subgroup/tab-drag/nest/tree/ensure/timer-click/hist/progress/folder tests.

