---
title: 'The menu like before: lines, no headings, nothing greyed'
type: 'fix'
created: '2026-12-31'
status: 'in-review'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-tabrail-menu/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Lynn, 2026-12-31, with a screenshot of the Ctrl+Space menu: "now that looks pretty bad?" tmux draws a greyed item with the dim attribute only, and her terminal shows no dim: the headings and the dead entries look like live ones. No line separates the sections, the menu has 37 rows, and her own tools moved to the bottom.

**Approach:** the menu reads like the one it replaced: groups with a line between, no headings, nothing greyed, her tools first. An entry that cannot work is not there.

**Groups, in this order, one separator between two groups that have entries:**

1. the entries of the file `@tabrail_menu_extra` names, as written, with no heading;
2. `w`, `Tab`, `d`, `s`, and `n`, `z` only where the pane's window is the dashboard (`@dash`);
3. `c`, `m`, `x`, `v`, `b`, `k`, `p`;
4. the chat's, only where the tab has a Claude and the chat menu is on: `push: VALUE (FROM)` (`1`) and `merge: VALUE (FROM)` (`2`) with the gate on; `review (N)` (`review` for a merge's mark, `3`) only with the gate on, something waiting, the `review` row on and lazygit on PATH; `tell me when it is done: on|off` (`4`);
5. `y`, `i`, `?`, `r`;
6. `send Ctrl+Space`.

`u` (restart the sidebars) is gone: `r` restarts them. The other entries keep their names, letters and commands; the chat's names are lower case, as the rest.

## Boundaries & Constraints

**Always:**
- No leading, trailing or double separator, with no Tools file, a rejected one, or any part of group 4 missing.
- A Tools entry whose letter tabrail also uses now wins (tmux takes the first): the file is the user's, and this is decided, not an accident.
- A window too short: all separators go first, then the done switch, then the note as today.
- Two tmux calls (three where tmux rejects the Tools file). `#{@dash}` joins the existing `display -p`, before `@tabrail_menu_extra`, whose path is everything after it.
- Files under 100 lines; README, `tabrail-keys.list` (and README's table of it), CHANGELOG with a `Check:` bullet; synthetic names; throwaway servers, one test at a time, her groups hash around each.

**Never:** a heading; a name that starts with `-`; anything that needs dim to be read; a change under `src/`; reading or parsing her Tools lines beyond what is done today.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Claude tab | gate on, nothing waits | groups 1 to 6; group 4 is `1`, `2`, `4` | N/A |
| Commits wait | `@gate_wait` `2;REPO` | group 4 has `review (2)` | N/A |
| Shell tab | no Claude | no group 4, one separator between 3 and 5 | N/A |
| Dashboard tab | `@dash` set | `n` and `z` after `d` and `s` | N/A |
| Gate off | settings page | group 4 is `4` alone | N/A |
| Chat menu off | settings page | no group 4 | N/A |
| No Tools file | option unset or file gone | the menu starts with group 2, no separator above | N/A |
| Rejected Tools file | a line tmux cannot read | the menu without group 1, the message as today | N/A |
| Letter twice | a Tools entry `c` | the key runs the file's entry | N/A |
| Short window | 24 rows | no separators, then no done switch, then the note | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-menu` (`part`, `build`, `fit`, the `display -p`), `tabrail-menu-items` (the sections' text, `S_END`), `tabrail-menu-chat` (`chat_why`, `chat_section`, `chat_done`), `tabrail-keys.list` (`menu` rows: `u` gone, the "greyed" wording).
- Tests: `test/tabrail-menu-test` (+ `-size`, `-more`, `-panes`, `-24`), `test/tabrail-menu-test-chat` (+ `-git`, `-more`), `test/tabrail-keys-test`. The `tools-dup` case of `-more` pins the old rule and flips. The `-24` fixture changes: regenerate it on purpose and read its diff.

## Tasks & Acceptance

**Execution:**
- [x] The change, tests, README, keys list, CHANGELOG under `## 2026-12-31`.

**Acceptance Criteria:**
- Given the real `tabrail-menu` on a throwaway server shown in an outer one, 233x92, with `menu-style bg=#1e1e2e,fg=#cdd6f4`, `menu-selected-style bg=#313244,fg=#b4befe,bold`, `menu-border-style fg=#6c7086`, `menu-border-lines rounded`: when captured with `capture-pane -p -e` on a Claude tab, a shell tab and the dashboard tab, then no row carries the dim attribute, the separators are as above, and every letter of the old menu is there where it did something. Put the three plain captures into the PR body and look at them yourself.
- Given each matrix row, then a test.

## Verification

**Commands:**
- the menu, chat and keys tests, `test/tabrail-panes-test`, `test/tabrail-panes-menu-test` -- expected: no FAIL, her groups hash unchanged around each.

## Implementation Notes

- **Shape.** `tabrail-menu-items` has one variable per group (`S_NAV` `w Tab d s`, `S_DASH` `n z`, `S_TAB` `c m x`, `S_PANES` `v b k p`, `S_TABRAIL` `y i ? r`, `S_END`); `tabrail-menu`'s `build SEP DONE` puts the file's lines, then those, then the chat's group in order, and `part` adds a separator before a group only where a group is already there and SEP is 1. `fit` has three tiers: all separators, then the done switch, then the note. `@dash` rides in the one `display -p` as `ROWS|DASH|FILE` (the file's path is all after the second bar), true as `if -F` reads it. `tabrail-menu-chat` makes no greyed entry: `chat_section` leaves `S_CHAT` and `S_DONE` empty where the chat has nothing to offer, and `review_label`'s text is made lower case in the menu only (`tabrail-gate review --label` and the sidebar's menu keep `Review (N)`).
- **Readings the spec chat confirmed.** `@dash` true when non-empty and not starting with 0; the file's lines stay unparsed (tmux itself drops a leading or repeated separator); chat names lower case in `tabrail-menu-chat` only; the tiers drop the done switch together with its group where the gate is off; `y` is in group 5; AGENTS.md's menu bullet is rewritten (it described headings and greyed entries); the keys test's stand-in answers `@dash` and a Claude pane with a mark and a lazygit; the real-server `u` press is gone.
- **New tests.** `test/tabrail-menu-test-groups` (the matrix row by row and 64 combinations), `test/tabrail-menu-test-look` (a real screen at 233 by 92 with the menu styles of a dark theme, a dim control, `LOOK_OUT=DIR` keeps the three screens), a `gen` that makes the stand-in's reply `ROWS|DASH|FILE` of a `ROWS|FILE` and `DASH=1`, `full`, `shape` and `seps` in `test/tabrail-test-lib-menu`. `test/tabrail-menu-test-24` is regenerated on purpose (a Claude tab, 24 rows, no file: the separators go, the done switch stays; its diff: `d` and `s` up with `w Tab`, the chat's `push`, `merge` and `tell me when it is done` after `p`, `y` after them, `u`, `n`, `z` and the greyed review gone).
- **Consequence to know.** A key the menu has no entry for (`u`, `n` and `z` outside the dashboard, `1` to `4` with no chat) leaves a tmux menu open, and the next Ctrl+Space presses its `send Ctrl+Space` entry: a `^@` into the pane. `n` and `z` used to close the menu through their `if -F` guard.

## Review Triage Log

| # | Source | Finding | Verdict |
|---|--------|---------|---------|
| 1 | advisor, edge 1 | a Tools file that starts or ends with its own `""` line counts a row more than tmux draws, so `fit` may drop the separators a row early | left: tmux drops a leading or repeated separator (the spec chat's probe), the file's lines are not parsed, the live file has none; AGENTS says it is the file's own |
| 2 | blind 1, edge 2, gap 3 | stale comments: `tabrail-menu` header and `fit` ("a 24-row window gets the menu before the chat"), README's `test-24` row | fixed |
| 3 | edge 3, gap 2, blind (design) | no entry for a key leaves the menu open, the next Ctrl+Space sends `^@`; the test that it stays open was dropped | fixed: `chat-more` presses `1 2 3 4 u n z` and checks the menu is open; AGENTS, CHANGELOG say it; spec-decided otherwise |
| 4 | edge 4 | an `@dash` with a `|` moves into the file's path | left: `tabrail-dash` and `tabrail-dash-keep` write `1` only |
| 5 | edge 5, gap 4 | `0*` as false is `if -F`'s rule, `#{?}` formats treat only `0` so; `0s` unpinned | fixed: `0s` pinned false in `-groups`; the formats elsewhere are out of this story |
| 6 | edge 6 | a backslash in tmux's error text in the note | left: before this story, single quotes are literal in tmux |
| 7 | edge 8, gap 7, gap 8, blind 3 | `tabrail-keys.list` rows: `n z` not marked dashboard-only, `1` to `4` conditions short, `r` does not say it restarts | fixed, README's table regenerated |
| 8 | edge 9 | a subshell per `build` for the Tools lines | left: about 1 ms |
| 9 | blind 2 | `REVIEW_NO` in `tabrail-gate-review` has no reader now | left: a file the gate's other scripts source; harmless |
| 10 | blind 4 | `shut` in `chat-more` returns early in the cut case and never signals a stuck menu | fixed: returns 1 after the loop; the early return is the cut case |
| 11 | blind 5 | an empty SGR (`\e[m`) would keep `dim` on in the look test | fixed |
| 12 | blind 6 | a letter of the user's file that tabrail also has shadows tabrail's entry | spec-decided (frozen block, Always) |
| 13 | gap 1 | a plain text row (a heading that does not start with `-`) is seen by no stand-in check | fixed: `rows == items + seps` in the 64 combinations, `rows == entries` on the real screens; mutant I6 killed |
| 14 | gap 5 | `more` labels claim more than they check; tmux dropping separators is pinned by no test | fixed: `n z 1` absent on the real screen, "first and last rows"; the dedupe is the spec chat's probe |
| 15 | gap 6 | `test/tabrail-menu-test-look` is a standalone test, in no runner, with no `herstate` guard | guard added; reported with the PR (a new test, one more in a suite count) |
| 16 | gap 9 | the `nolg` check no longer names the reason | left: it is two-sided (`ro` and `nl` against the `two` check) |
| 17 | advisor 1 | nothing pins the file's path with a `|` | fixed: `a|b` folder, `@dash` set and not |
| 18 | advisor 2 | the flake of the chat limit check was put down to a slow menu | fixed: the cause was the menu a previous check left open (a key with no entry); the polling went, AGENTS names the cause |
| 19 | advisor 3 | CHANGELOG's `review (2)` check lacks the lazygit and `Review` row conditions | fixed |
| 20 | advisor 5 | the scrub regex hit a line of the test's synthetic HOME folder | false positive: an existing line, changed only in `heads` to `shape` |

## Verification record

- No `src/` change, no cargo run. Shell tests, one at a time, the groups file's hash the same around each: `tabrail-menu-test` 51, `tabrail-menu-test-chat` 26, `tabrail-keys-test` 13, `tabrail-menu-test-look` 6, `tabrail-notify-test` 31 (its `-more` reads the menu's done label, now lower case), `tabrail-panes-test` 31; `tabrail-panes-menu-test` ran 0 checks (it skips: the file has no pane entries), which is a skip and no pass. Not run: the full suite (the spec chat's).
- The I/O matrix, row by row: Claude tab, commits wait, shell tab, dashboard tab, gate off, chat menu off, no Tools file, letter twice (`-groups`, the file's entry first; `-more` presses `c` for real: the file's entry runs), rejected Tools file and short window (`-size`; the 24-row text `tabrail-menu-test-24`; `-more` and `-chat-more` at tmux's own limit).
- The acceptance criterion: `tabrail-menu-test-look` on a throwaway server in an outer one of 233 by 92 with the given `menu-*` styles, `capture-pane -p -e` on a Claude tab (commits waiting), a shell tab and the dashboard tab (`@dash` set on a plain window): no cell of the menu dim (the SGR parameters are read as such, `38;2;r;g;b` and `48;2` skipped), the groups and lines as the table says, and a control with a greyed entry showing 12 dim cells on the same screen. The three plain screens were read by eye (cropped to the menu box in the PR).
- Mutants on the real files (committed first, restored by the runner, `git status` clean after): 30 killed (the leading, doubled and missing separator, the separators kept in a short window, the file after `w`, `n z` always or never, `@dash` `0` as true, the `|` in the path, the tiers swapped or off by one, no separator before `send Ctrl+Space`, a lower-case review label missing, the done switch before the gate check, review without `review_ready`, the chat menu off ignored, the gate off ignored, a capital `push`, a capital `tell me`, the done label swapped, `u` back, `y` in the panes' group, a `-Tabs` heading, a plain `Dashboard` heading, a greyed `copy mode`, `d` renamed, the tilde of the file's path, the look test's dim parser and its dim control); one more was an unused variable (C7, no behaviour) and was replaced by C7b, killed.
- Scrub of the added lines of `git diff e49d04d HEAD` and of every commit for a scratch path or a debug file name: no hit but the synthetic HOME line (triage 20). Every touched file is under 100 lines, README, CHANGELOG and AGENTS apart.
