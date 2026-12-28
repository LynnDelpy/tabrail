---
title: 'The chat section of the menu'
type: 'feature'
created: '2026-12-26'
status: 'done'
baseline_commit: '1fa95b7be6b0c7c3309b167f5f2dcf3a647f2ed1'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-tabrail-menu/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/push-gate.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the gate's values and the review live in the tab's right-click menu and a key; the menu Lynn opens all day does not show them (SPEC CAP-2).

**Approach:** the Chat section of `tabrail-menu` for the current pane's tab: where a Claude runs (the chat's pane as story 4 of the gate picks it), `Push: VALUE (from pane|project|global)`, `Merge: VALUE (…)`, each cycling blocked, once, allowed, default through `tabrail-gate set` and the `sidebar-refresh` buffer (default is `set KIND unset`: the chat has no value of its own and the project's line or the file's value decides, as the tab's right-click menu has it), and `Review (N)` where `@gate_wait` says N (`Review` for a merge's mark, no count; `tabrail-gate review PANE CLIENT`, which the sidebar's menu runs, and `tabrail-gate review --label PANE` says whether there is an entry). The value and where it came from are asked of `tabrail-gate value` at open. A tab with no Claude, a tab with nothing waiting, the `review` row off in the settings page or no lazygit on PATH (for Review only) and the gate switched off in the settings page grey their entries (`-`), the last one saying why.

## Boundaries & Constraints

**Always:**
- The same values the tab's right-click menu and the hooks read (one resolution, `tabrail-gate`); no second copy of a rule.
- At most three tmux calls to open the menu, with this section included.
- Letters plain and unique (story 1's test).
- Files under 100 lines; `test/tabrail-menu-test-chat` with fake Claude panes and scratch repos as the gate's tests have them; README, AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a second place that writes `@gate_*`; reading a repo.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Claude tab | pane option unset, project line allowed | `Push: allowed (project)` | N/A |
| Cycle | the push letter | blocked then once then allowed then default then blocked, the next hook call sees each (default: no pane option) | N/A |
| Review | `@gate_wait` `2;REPO` | `Review (2)` runs the review | N/A |
| Merge mark | `@gate_wait` `merge;REPO` | `Review` (no count) runs the review | N/A |
| Nothing waits | no option | `Review` greyed | N/A |
| Review off | the settings page's `Review` row off, or no lazygit | `Review` greyed, says why | N/A |
| No Claude | a shell tab | the three entries greyed | N/A |
| Split | two Claudes | the chat `tabrail-gate-pick` finds (`Tab::chat`: the only Claude pane, else the pane `@claude_multi` names, else the first) | N/A |
| Gate off | the settings page says off | greyed, says `gate off` | N/A |

</frozen-after-approval>

## Code Map

- Story 1's `tabrail-menu`, the gate's `tabrail-gate` (`value`, `set`, `review`), `tabrail-gate-pick` (its awk finds the chat: the same rule as `Tab::chat` in `src/model/tab.rs` and `tabrail-jump`; change them together).
- Tests: `test/tabrail-menu-test-chat`.

## Tasks & Acceptance

**Execution:**
- [x] The section, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (Ctrl+Space on a Claude tab: `Push: blocked (global)`, press its letter: `blocked (pane)`, again: `once`: the strict cycle of the matrix; the bullet said `once` for one press, changed with the spec chat's word).

**Acceptance Criteria:**
- Given each row, then the menu's entries and the pane option.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-menu-test`, `test/tabrail-menu-test-chat`, `test/tabrail-gate-test`, `cargo test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `tabrail-menu-chat` (new, sourced by `tabrail-menu`, 57 lines: the chat as the pick finds it, the three entries, the greyed cases, the bounded origin lookup), `tabrail-menu` (61: sources it, one tmux process with `display -p` and `list-panes`, `Chat` after `Tabs`, a third tier in `fit`), `tabrail-gate-resolve` (`gate_by`, `gate_file` split in two and setting `GATE_FROM`, `gate_from`; 78), `tabrail-gate-review` (`review_parse`, `review_label`, `REVIEW_NO`; `review_mark` and `--label` use them; 75), `tabrail-settings-read` (`settings_any_project`; 69), `tabrail-gate-pick` (its header names the fourth copy of the rule), `tabrail-keys.list` (three `menu` rows, README's table regenerated). Tests: `test/tabrail-menu-test-chat` (+ `-git`, `-more`, 20 checks) and `test/tabrail-test-lib-menu` (the stand-in tmux, `gen`, `items`, `pl`: moved out of `tabrail-menu-test`). README, AGENTS.md and CHANGELOG say the section, the calls, the tiers and the `Check (menu, chat)`. `src/` and `tabrail.tmux` are untouched (no perf run).

Readings (the spec chat's yes, 2026-12-28, with its changes):
- One tmux process, `display -p … \; list-panes -t PANE -F …` (the chat's fields: `window_panes` and one line per pane with the sidebar, reader, slot and corner marks, the command, `@claude_multi`, `@gate_push`, `@gate_merge`, `@gate_wait` and the path), then `source-file -`: still two calls, three where a Tools line is rejected. No `tabrail-gate value` or `review --label` process: each asks tmux again.
- **Frozen sentences the build departs from, named:** "asked of `tabrail-gate value`" and "`tabrail-gate review --label PANE` says whether there is an entry" (the menu calls the gate's own functions on what the one call returned: `gate_from` with `gate_by`, which `gate_file` now uses too, and `review_parse` and `review_label`, which `--label` uses too; `test/tabrail-menu-test-chat` compares the menu with the real `tabrail-gate value` on every combination of pane value, project line and global value, and with the real `--label` on six marks); "no second copy of a rule" and "the split rule is the pick's lookup" (a fourth bash copy of the pick's rule, with `Tab::chat` and `tabrail-jump`: AGENTS.md says four, the test compares it with `tabrail-gate-pick`'s on six tabs, one with a real floating corner); "Never: reading a repo" (read as no status, count or log: the origin URL is the gate's own lookup, `git remote get-url origin` in the chat's folder, 0.4 s, only for a chat with no value of its own while the file has a project line at all).
- The cycle is the frozen matrix's, strict, on the pane's own value, no exception: blocked, once, allowed, default (`unset`), blocked. A press from `Push: blocked (global)` gives `blocked (pane)`, the next `once`: the Check bullet of the Tasks (not frozen) said `once` for one press and now says what the cycle does.
- Letters `1` Push, `2` Merge, `3` Review (the plain letters left were a, h and l). Greyed entries keep their key (tmux hides it and does not act on it), so the uniqueness check and the keys test still see `1 2 3` on every tab; their command is a message, never run.
- Reasons, in the order they are checked: no Claude in this tab, gate off, chat menu off (Alt+i) (all three greyed, the last entry says which); then Review alone: off in settings, no lazygit, nothing waits. A missing jq or hook is not "off". The `menu off` row also greys this section (the spec chat's word).
- Height: `Chat` is a heading and three rows on every tab, +4 rows. A third tier in `fit` drops the separator in front of `send Ctrl+Space` after the headings (tabrail's own entries are 22 rows and show on a client of 24); pinned at the stand-in and on the real server at rows + 2 and rows + 1.
- **tmux cuts a tall menu, it does not hide it, and keeps the status line's row free** (probed on 3.8, a title as the menu has: on a client of 24 rows with no status line a menu of 22 rows is whole, 23 or more come without the bottom border and the rows past the 23rd; with a status line 21 are whole): story 1's sentence "tmux shows no menu taller than the client … 23 do not" was too strong, and its budget, `#{client_height}`, counts the status line's row, so on a client with a status line the menu lost its last row (`send Ctrl+Space`) at exactly the rows it needed. **A story-1 budget fix, named:** the first call asks `#{window_height}` (the client's rows less its status line: probed 24 | 23 | on, 24 | 24 | off, 24 | 22 | 2), the calls pin names it, and a real-server pin runs with the status line on (rows + 3 whole with headings, rows + 2 without them and complete; mutant `client rows instead of window rows` killed). README, AGENTS.md and CHANGELOG say what the probe shows; a cut menu loses `send Ctrl+Space` and Tools, and the tier pin on the real server checks the note and that the last row is not drawn.
- Story 1's and 2's pins that changed for the section, named: `n0` of `tabrail-menu-test` (the table plus 6, was 3), the sections check (`Tabs: …; Chat: 1 2 3; Panes: …`), every heading list (Open, Tools, the no-Tools cases, the sizes: `Tabs Chat Panes Dashboard tabrail`), the first call of the calls pin (`display -p … ; list-panes -t %1 -F …`), `r1 - 6` for six headings and a derived height (`rn + 2`) where it was `28`, the stand-in (answers `list-panes` lines with the `display`, a Claude pane by default), `items()` and keys-test's letter extraction (a greyed entry with a key counts), and `tabrail-keys.list` with the three rows. No other pin changed; every existing gate, settings and keys test is green unedited (`tabrail-gate-test` and its siblings, `tabrail-settings-test`).
- Key to menu measured on a throwaway server through the outer one (15 presses each, to the screen): shell tab median 30 ms (28 to 39) against 26 (25 to 33) before; a Claude with values of its own 32 (30 to 50) against 27; a Claude with no value of its own and a project line, which runs the one `git`, 36 (33 to 109, one outlier) against 27. README and CHANGELOG say about 30 ms, 28 to 40.

## Review Triage Log

Three reviewers (blind 15 findings, edge-case 8 and 3 claims, verification-gap 2 gaps and 1 other) and the advisor's first pass (a key kept on greyed entries, both stand-ins answering only `display`, no `timeout` inside `gate_origin`, the strict label parse). Duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Advisor: a greyed entry as `"-NAME" "" ""` would read as a heading in `heads()` and `sect()` and hide `1 2 3` from the uniqueness and keys checks | high | patch | greyed entries keep their digit and a message as command (probed: tmux hides the key and the press does nothing); `items()` and keys-test's extraction accept a name that starts with `-` followed by a key; `n0` is the table plus 6 |
| Advisor: `tabrail-menu-test` and keys-test's stand-ins answer only `display` and break silently | high | patch | the order is `display … \; list-panes …`, so both still dispatch on `display`; the stand-in prints the panes after it; the calls pin names the whole first call |
| Advisor: a `timeout` inside `gate_origin` would read a slow git as "no origin" and could let a push through that a project line blocks | high | patch | `gate_origin` is untouched; `gate_file` is split into `gate_origin` and the pure `gate_by` (the hook path does what it did, every existing gate test green unedited); the menu's own `timeout 0.4 git …` says no answer (124 to 127) and shows `default` |
| Advisor: `review_label` must apply every check of `review_mark` | high | patch | `review_parse` (the regex, no control character, no `;` at the end) is one function, `review_mark` and `--label` use it; the parity test has `2;/x;`, `0;/x`, junk and none |
| VG / Edge / Blind: the `tabrail-menu-chat is not readable` guard is never run, and a missing file that `tabrail-menu-chat` sources goes unseen (the file's last statement is a function) | high | patch | the three `source`s end in `|| return 1`; `tabrail-menu-test` runs a copy with the items and no chat file and one with the chat file and no `tabrail-gate-review`: one message, exit 0, no menu (mutant `nested source unguarded` killed). Falling back to a menu without Chat is not done: a missing items file also opens nothing, and the message says what to fix |
| VG / Edge: `chat_find` needs the number of lines to equal `#{window_panes}`, unproven with a floating todo corner | medium | patch | probed on 3.8: a tab with a floating pane lists it and counts it (3 and 3); the real-server test has a tab with a `new-pane -B none` pane marked `@corner`, and the menu and the pick find the same chat there |
| Edge / Blind: a TAB inside an option shifts the fields (`@gate_push` = `x<TAB>:allowed` reads `:allowed` as Merge) | medium | patch | a line whose path field holds a TAB is not whole (one extra tab always ends in the last field): no chat; pinned in the forged-pane check (mutant `tab in option allowed` killed) |
| Edge / Blind: `chat_origin` reads a missing `git` or `timeout` (127) as "no origin" and shows `(global)`; a git stuck in an uninterruptible wait holds the menu | medium | patch / noted | 124 to 127 are no answer: `default` with no parenthesis (pinned with a git stand-in that exits 127, and 128 as an answer of none; mutant `git 127 is none` killed); a process in the D state ignores SIGTERM and SIGKILL alike, no flag helps: the menu would wait as the hook does |
| Edge / Blind: with a Tools file the three always-present rows cost Tools room: on a client of 24 rows none of her lines fits after the third tier, where two did | medium | noted (the spec chat's choice 7) | the agreed tiers: headings, then the separator; the cut menu keeps working keys and loses `send Ctrl+Space` and Tools; README and CHANGELOG say what shows on 24 rows and that Tools may not; collapsing the three greyed rows for a tab with no Claude was ruled out (the row count stays the same on every tab) |
| Edge / Blind: a Tools entry on `1`, `2` or `3` is shadowed (the first letter wins), with no message | low | patch (doc) | the CHANGELOG Check says to move such an entry; README says the first entry with a letter wins; the keys list and the test see the letters of the menu |
| Edge / Blind: NEXT is computed when the menu opens, so a press after a spent `once` or a fast second press repeats or skips a step; the menu closes with no confirmation | low | noted | every menu in tabrail fixes its commands when it opens (the sidebar's menus write explicit values, this one a step); a press does what the entry said when it opened; the tests settle 0.8 s between presses; a confirmation message or a press-time `cycle` in `tabrail-gate` is a later story |
| Edge / Blind: a window-level or global `@gate_*` is read through `list-panes -F` and labelled `(pane)`; `unset` of the pane's option cannot remove it | low | noted | nothing writes a window-level `@gate_*` today and the hook reads the same inherited value (AGENTS.md says so), so the value in force is right; only the word `(pane)` would be; `gate_value` has the same reading |
| Edge / Blind: `Push: allowed (project)` is the value for the chat pane's folder, while the hook judges every directory a command runs in | low | patch (doc) | README says "for the folder of the chat's pane" and that a push from another folder is judged by that repo's line; the sidebar's menu is the same |
| Edge / Blind: the frozen text says "Never: reading a repo", "asked of `tabrail-gate value`", "no second copy of a rule" | medium | noted (the spec chat's yes to readings 1 to 3) | named above under the departures; the sidebar's `Origins` thread is not reachable from a bash script, and each `tabrail-gate` process is a tmux call the budget of three does not have |
| Blind: the pointers to the chat rule are stale (`src/model/tab.rs` says a third place); the new copy is compared with the pick only | low | patch / noted | `tabrail-gate-pick`'s header names the fourth copy and AGENTS.md says four; `src/` is not touched (a comment there would bring a perf run: the spec chat's word); one sourced function for the rule is a bigger change; the pick is the copy the story names |
| Blind: `gate_file` and `gate_from` repeat the steps; `GATE_FROM` says `project` or `global` after `gate_value` even where the pane's value won; the `gate_by` comment said "REPLY empty" | low | patch (comments) | the header of `gate_from` says what `GATE_FROM` is for, and `gate_by`'s comment says the caller goes on to the global value; `gate_file` stays as the hook's own path |
| Blind: the settings file is read up to eight times per open | low | noted | the loops are `read` over a file of a few lines (one more per `tabrail-gate project`); measured: 28 to 40 ms to the screen |
| Blind: in a tab of two Claudes the entries change the winner, not the pane Ctrl+Space was pressed in | low | noted | the frozen matrix says the pick's lookup; the right-click menu is the same |
| Blind: the greyed reasons diverge from `REVIEW_WHY` and `gate off` has no `(Alt+i)` | low | noted | the names are the spec chat's; `REVIEW_NO` is the short key of the same reason `review_ready` already finds |
| Blind / VG other: README says the right-click entries do not check the gate row, the Ctrl+Space ones do; `Chat menu` row governs both; `settings_any_project` missing from the two lists | low | patch (doc) | the README says the difference where the Chat entries are described, the `Chat menu` row is named there, `settings_any_project` is in README's and AGENTS.md's lists of the bash reader |
| Blind / VG: `settings_any_project` is not tested by itself; `hk` is skipped at press 2; the 900 ms bound and fixed sleeps may flake; the new tier is pinned only on the stand-in | low | patch / noted | six cases of `settings_any_project` (no newline, CRLF, a bare key, a comment, `projects`, empty, none); the real server has the tier pin at rows + 2, + 1 and the cut one (the note and the missing last row); `once` is spent by a hook call, so a press 2 check would change what it tests; 442 ms measured against 900, the sleeps are the suite's style |
| Edge / Blind: the CHANGELOG Check omits the digits of Tools and the lost Tools room | low | patch | both are in the bullet |
| Own: story 1's "tmux shows no menu taller than the client" | medium | patch (doc) | probed: tmux cuts it (see the notes); README, AGENTS.md and CHANGELOG corrected, the real-server pin checks the note and that the last row is not drawn |
| Advisor: the budget `#{client_height}` counts the status line's row, which tmux keeps free of a menu: on a client with a status line the tier-3 menu (22 rows on 24) would be cut at its last row, `send Ctrl+Space`, with no note | high | patch (a story-1 budget fix) | probed on 3.8 (`status on`: 24 rows, 21 items whole, 22 cut; `status off`: 22 whole, 23 cut; formats `24 \| 23 \| on`, `24 \| 24 \| off`, `24 \| 22 \| 2`): the first call asks `#{window_height}`; the real-server pin with `status on` (rows + 3 shows the headings and every row, rows + 2 drops them and shows every row) fails with the old budget |
| Advisor: mutant `gate_by clears nothing` (the `[[ -n $2 ]] &&` guard removed) survived | low | noted (equivalent) | with an empty URL `settings_project` can match only a bare `project` line (no URL), whose push and merge fields are empty too, so it returns 1 either way and the caller goes on to the global value, as before; the story-2 survivor T2 was the same kind |

## Verification record

On the tree that is pushed (one commit on the release tip `1fa95b7be6b0c7c3309b167f5f2dcf3a647f2ed1`):
- `test/tabrail-menu-test-chat` (new): 20 ok, rc 0, no FAIL, her groups file's hash `d42e44bd9c47` the same around it. The other commands, one at a time with the hash around each, all rc 0: `cargo test --offline` 655 passed and 7 more (unchanged: `src/` is not touched), `tabrail-menu-test` 43 (story 1's pins edited for the section and the budget, named in the notes; three new: the third cut on the stand-in, on the real server, and the status line), `tabrail-keys-test` 13, `tabrail-gate-test` 36, `-forms` 25, `-git` 26, `-menu` 22, `-review` 27, `-slow` 8, `-wait` 21 (all unedited), `tabrail-settings-test` 22, `tabrail-panes-menu-test` 6, `tabrail-args-test` 11.
- Matrix rows, each by a test: Claude tab with a project line (`Push: allowed (project)`, a worktree too), the cycle (the table, the walk of five renders, and Ctrl+Space with 1 four times on the real server: `blocked (global)`, `blocked (pane)`, `once (pane)`, `allowed (pane)` and the hook's value and refusal after each), Review (`Review (2)` runs the review through a fake lazygit with `-p REPO`), the merge mark (`Review`), nothing waits, the Review row off and no lazygit (a PATH of one folder), no Claude, the split (six tabs against `tabrail-gate-pick`), the gate off, and the chat menu off.
- Mutants of the pins on the real files, 46, each through the test that owns the pin (the file restored by `git checkout --`): 45 killed by real FAILs, one equivalent (`gate_by clears nothing`). Two survived at first and were killed after their pin was written (`menu off before gate off`, `parse allows control`), one first ran as a syntax error and was redone (`tab in option allowed`). They cover the chat rule (flag, first, `claudex`, a marked pane, a bad line, the count, `window_panes`), `gate_from` and `gate_by`, every step of the cycle, the git lookup (no timeout, 3 s, no skip without a project line, once for both kinds, a status of 127, an unknown answer), the reasons and their order, `review_parse` and `review_label`, the keys 1 2 3, the pane id and the client in the commands, the heading's place, both height tiers, `list-panes`, the broken installs, `settings_any_project`, the keys list row and the status-line budget.
- Probes (tmux 3.8, throwaway servers): `list-panes -t %N` lists the pane's window and the floating corner is listed and counted by `#{window_panes}`; a greyed entry with a key shows no key and does nothing when pressed; a menu taller than the window is cut (drawn without its bottom border), 22 rows are whole on 24 with no status line and 21 with one; `#{window_height}` is 24, 24 and 22 for `status` on, off and 2 on a client of 24 rows; tmux prints a newline and a tab of a path or an option as they are (`#{q:}` keeps them), which the line check answers. Key to menu through the outer server, to the screen, 15 presses: shell tab median 30 ms (28 to 39), a Claude with values of its own 32 (30 to 50), a Claude with no value of its own and a project line (the one `git`) 36 (33 to 109, one outlier); the menu before: 26, 27 and 27.
- Scrub of the added lines and the PR text against the real-name files and the pattern list: nothing; frozen block `5f349b9d0979` untouched; every file of code or test is under 100 lines (`tabrail-menu-test` 79, `tabrail-keys.list` 78, `tabrail-gate-resolve` 78); `src/` and `tabrail.tmux` untouched (no perf run).
- Not run by me: her live client with its status line, the vmConfig binding (Ctrl+Space in her own menu: the Check needs it), the real lazygit, a chat of her own, two attached clients, a tmux other than 3.8.
