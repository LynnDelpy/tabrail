---
title: 'Split, close and move between panes from the keyboard'
type: 'feature'
created: '2026-12-19'
status: 'done'
baseline_commit: '1d1770fe4911610ec0c2b3d084487f9bdcc19af8'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-split-tab/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** tmux can split a pane, but Lynn has no prefix key (Ctrl+Space opens a menu) and no free Alt key to do it with, and a careless split or resize can move the sidebar or the reader strip (GitHub issue #94).

**Approach:** Ctrl+Space menu entries split the tab's work area side by side or stacked and close the current pane, and a key table `panes` (entered from the menu, as `sidenav`) moves between the panes and splits and closes too. A helper does the work so that the sidebar and the reader strip never change.

## Boundaries & Constraints

**Always:**
- `tabrail-panes ACTION WINDOW PANE [CLIENT]` (bash, under 100 lines, one `list-panes` to look): `split-h` and `split-v` (`split-window -h|-v -t PANE -c "#{pane_current_path}"` of the active content pane; the new pane takes the keyboard), `close` (`kill-pane` of the active content pane after the menu's own confirmation like "close tab"; the last content pane: refused with a one-second message, the tab is closed by the existing Close), `left right up down` (`select-pane -L|-R|-U|-D` among content panes: never into the sidebar, the reader strip, a slot or a corner: tmux's directional choice that lands on one of them is repeated or refused with a message), anything else exits 0 silently. A `@dash` window refuses all with a one-second `display-message` ("the dashboard is not split"); a message escapes `#` and `%` as `tabrail-nav` does.
- `tabrail-panes.tmux` sourced by `tabrail.tmux` (one line; `tabrail.tmux` is over 100 lines: no more lines than that), the key table `panes` bound like `sidenav` in `tabrail-keys.tmux`: arrows and `h j k l` move and stay in the table, `|` (or `v`) and `-` split and stay, `x` closes and stays, Enter, Escape and `q` leave, any other key leaves and is dropped, a root key bound elsewhere does its job. No root keys at all: `run-shell` without `-b` as `tabrail-nav` does (a quick key reads the pane the last one chose).
- vmConfig `tmux-menu.conf` (its own `lde/` branch, PR, merge, ff-only, groups hash unchanged): entries for split side by side, split stacked, close pane and `panes` (the table), each with a key no entry uses today (the file's list: g o f w t Tab d n z s c m x y e r C-Space; pick e.g. `v`, `b`, `X`, `p` and write them into the comment line there, README and CHANGELOG); the table's entry shows a four-second hint as `s` does.
- The invariant, proven with `window_layout` and the panes' sizes on a throwaway server before and after each action (and after a terminal resize in between): the sidebar's width and height, its place at the left, the reader strip's (or slot's) size and place across the bottom, `@sidebar_width` and every other tab are exactly as before; a split of a pane as wide as the whole work area is the case the AGENTS.md trap names (`resize-pane -x` climbs): no resize call at all is used, only `split-window` and `select-pane`; a closed pane gives its cells to a neighbour in the work area, never to the sidebar (test with two and three panes, side by side and stacked).
- Tests: `test/tabrail-panes-test` (the helper, the table, the refusals: dashboard, the last pane, a key leaving the table; each action's invariant) one at a time on a throwaway server, real keys sent to the outer server (the way `tabrail-nav-test` does); README (the entries, the table, the keys), AGENTS.md (`tabrail-panes`, `panes`), CHANGELOG line and `Check:` bullet (Ctrl+Space `v`: a pane beside, the row's count mark 2, Ctrl+Space `p`, arrows to move, `x` to close).

**Never:** a root key, a Shift key, `resize-pane`, `select-layout`, `move-pane` or `swap-pane` on the sidebar or the reader strip, splitting the dashboard, a pane picker in the sidebar.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Split | Ctrl+Space `v` in a work pane | a pane beside it in the same folder, focus in it | N/A |
| Stacked | the stacked entry | a pane under it | N/A |
| Move | `←` in the table | the pane to the left, never the sidebar | at the edge: message |
| Close | `x` with two panes | the active pane gone, its neighbour grows | the last pane: refused with a message |
| Dashboard | any action in a `@dash` tab | message, nothing changes | N/A |
| Resize | terminal resized after a split | sidebar width and strip as without a split | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-keys.tmux` and `tabrail-nav` (the model: `%hidden`, `run-shell` without `-b`, the table's rules), `test/tabrail-nav-test` and `-keys` (key tests on a throwaway server), `~/Dev/vmConfig/tmux-menu.conf:8-27` (the entries and keys), `tabrail.tmux` (the `source-file -F` lines :107-113), `tabrail-tmux` (`reap` :81, `close` :90), `AGENTS.md` (the `resize-pane -x` pitfall and the layout hooks), `README.md`, `CHANGELOG.md`; story 1 of this spec (the count mark) is merged first.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-panes`, `tabrail-panes.tmux`, `tabrail.tmux` (one line)
- [x] `test/tabrail-panes-test` (+ `-keys`)
- [x] vmConfig `tmux-menu.conf` -- entries (own branch and PR, last)
- [x] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a work tab, when the menu entries and the table split, move and close, then each action does it and the sidebar, the reader strip, `@sidebar_width` and the other tabs are exactly as before.
- Given a dashboard tab or the last pane, then a message and no change.

## Verification

**Commands:**
- `test/tabrail-panes-test`, `tabrail-nav-test`, `tabrail-split-test`, `tabrail-reader-test`, `tabrail-dash-grow-test`, then every `test/*-test`, one at a time; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf` -- expected: no FAIL.

## Implementation Notes

- **Two PRs.** tabrail `lde/split-tab-3-keyboard` (`tabrail-panes`, `tabrail-panes.awk`, `tabrail-panes.tmux`, one `source-file` line in `tabrail.tmux`, `model/tab.rs`, `tabrail-jump`, `agents/select.rs`, tests, docs) and vmConfig `lde/menu-panes` (four entries in `tmux-menu.conf`; not merged by the builder). Menu keys, free in the file: `v` split beside, `b` split below, `k` close pane (asks first), `p` the table. The story's example `X` is Shift+x: her menu header says plain keys only and this story's own Never list bans a Shift key, so `k` (kill) replaces it. Written into the menu's comment line, README and CHANGELOG. The real file was driven on a throwaway server (C-Space then `v`, `b`, `k` with `n` and `y`, `p` then `h`, Escape): all work, no key is listed twice.
- **The close case, probed before the helper was written.** A side-by-side split puts a sibling beside the work pane, so killing the first one could have given its cells to the sidebar. On tmux 3.8, with the reader bar and with a slot, side by side and stacked, the first work pane killed: the sidebar stays 26x41, the bar or slot where it was, `@sidebar_width` unset. No workaround is needed; `tabrail-panes-test` keeps the proof (two and three panes, first, middle and last, both directions, both kinds of tab).
- **The pane a jump gives the keyboard to** (the peer's direction, `Tab::jump_pane`, `tabrail-jump`'s awk, `agents/select.rs`): the pane `@claude_multi` names when it is one of the tab's own content panes that runs `claude`; else the first pane that runs `claude` in the window's order (the order `list-panes` gives); none for a tab of one pane, so such a jump is byte for byte what it was. Alt+0 sends `select-window` and `select-pane` in one tmux call; the agents panel sends two commands (control mode: one command a reply), the pane id checked as `%N` as the window id is. Alt+0 with the target tab already shown still does nothing (it never moved the keyboard of the tab you are in): the peer may want it to select the Claude pane there, a one-line change in the awk's caller.
- **The record of the winner** (`Tab::record_pane`, the peer's second item): one Claude: its pane; two or more: the pane the flag names when it is a Claude pane of the tab; a flag that names none (empty, stale, a shell, another tab's pane): none, as before. A record of the first Claude would correct the window's state, which is the winner's, and show the wrong one. New limit: a stuck `waiting` corrected from the winner's record can show `◇` while the other Claude works, until that Claude's next hook event.
- **`tabrail-panes`**: one `list-panes` (place, size, the sidebar, bar, slot, corner marks and the window's `@dash`), `tabrail-panes.awk` decides, one tmux call acts: `split-window -h|-v -t PANE -c '#{pane_current_path}'` (no `-f`), `select-pane -t BEFORE ; kill-pane -t PANE`, `select-pane -t NEAREST`, or `display-message`. Moves are geometry over content panes only (tmux's own `select-pane -L` can land in the sidebar, and undoing it is two focus changes and two `window-pane-changed` hooks): the nearest pane that way sharing rows or columns, the one sharing most cells on a tie, the first in the window's order after that; no wrap at an edge (the matrix says message). When PANE (the pane the key came from) is not a content pane (the sidebar has the keyboard, the menu opened over a corner): a split acts on the tab's first content pane (as the row speaks for it), a move brings the keyboard to it, a close refuses (`no work pane has the keyboard`): a destructive action is never aimed at a pane nobody chose. A close gives the keyboard to the pane before the dead one first (else tmux hands it to the pane that had it last); a window with one content pane refuses.
- **The table `panes`** has no confirmation on `x`: the frozen text says the menu's entry confirms ("the menu's own confirmation like close tab") and the table's `x` "closes and stays"; a table is entered on purpose. The menu's `k` asks `close this pane? (y/n)`. `v` and `|` split side by side (`|` needs AltGr on her layout, `v` does not), `-` stacked, Enter, Escape and `q` leave, any other key leaves and is dropped, one bound in the root table does its job (tested with F9). No root key (`list-keys -T root` unchanged; a test pins that the file binds none).
- **`tabrail.tmux`**: one `source-file` line, and the comment above the keys' line extended in place: no comment line of its own, 116 lines (was 115).
- **Limits, documented.** (1) A tab shown with its reader bar always: a close or split in a tab with a slot is proven by calling the helper for a tab not shown; the keys act on the shown tab. (2) A zoomed window: tmux's own rule applies to `split-window` (it unzooms). (3) With two equal neighbours the first in the window's order wins, not the one last used (tmux's `select-pane -R` remembers). (4) A pane id that is not `%N` or a window id not `@N` makes the helper exit silently. (5) Alt+0 and Enter never name a pane for a tab of one pane. (6) A `jump_pane` of a window whose Claude panes the flag names wrongly is the first one, not the one most urgent.
- **After the review** (the triage log below): a split tmux has no room for says `no room to split`; a move in a zoomed tab says `the tab is zoomed` (the zoomed pane reports the whole window and the others their old places, tmux 3.8: probed) and a split unzooms it, as tmux does; Alt+0 and the agents panel use `select-pane -Z`, because a plain `select-pane` unzooms a zoomed window (probed), so a jump leaves a zoom where it was (it moves to the Claude's pane); the menu's `k` asks `close this pane? (y/n)` (`#P` is the pane's index, the sidebar being 0); `tabrail-jump-test`'s checks G and M expected the old contract (Alt+0 leaves the active pane alone) and now expect the Claude pane to have the keyboard; `model::MULTI` is named beside `FIELDS` with a compile-time check of the field's name; `test/tabrail-panes-menu-test` runs vmConfig's real menu file (it skips while the live copy has no entries).
- **Verification:** `cargo test` 419 + 7 (was 413 + 7). The full suite one test at a time, 50 tests, every rc 0, the groups file's hash unchanged around each (47 old tests, `tabrail-jump-pane-test` 20 ok, `tabrail-panes-test` 31 ok, `tabrail-panes-menu-test` skips on the live vmConfig; `tabrail-jump-test` 17 ok after the G and M update). 35 hand-made mutants of the new code: 34 killed (P14 and P15, the tie of two equally near panes, after the spec owner's review), A5 (the `%N` regex in `tabrail-jump`, whose value is `-` or a tmux pane id) is equivalent. The real menu file (vmConfig's `lde/menu-panes`, `TABRAIL_VMCONFIG`): `tabrail-panes-menu-test` 6 ok. Perf, `tabrail-perf-test 5 75`, head against the release tip 1d1770f, ABBA twice (head, base, base, head, base, head, head, base), 75 tabs: tab switch median 27.5 ms on both (head 27 to 29, base 27 to 28), slowest switch head 36, 36, 38, 41 ms and base 37, 37, 41, 44 ms, hook 11.1 to 11.3 ms head and 10.9 to 11.9 ms base, sidebar idle 0.65 to 0.68 % on both, groups hash unchanged: no cost measured.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| verification-gap: only the last pane of three pins where the keyboard goes after a close | medium | patch | the loop in `tabrail-panes-test` asserts the active pane after each close (the pane before the victim, the second for the first); mutant Q1 (always the first) killed |
| verification-gap, blind: the menu entries `v b k p` are never run by a test (the F keys stand for them) | medium | patch | `test/tabrail-panes-menu-test` sources the real menu file (`$TABRAIL_VMCONFIG` or `~/Dev/vmConfig`, skips while it has no entries) and drives C-Space v, b, k with n and y, p, h, Escape: 6 ok against the PR's file |
| edge-case: `tabrail-jump-test` G and M still assert that Alt+0 leaves the active pane alone | high | patch | true, the new contract gives the Claude pane the keyboard: G and M now expect it (`1claude`, `0bash 1claude`); the test ran 17 ok after |
| edge-case, blind: a zoomed tab: a move reads the zoomed geometry, a plain `select-pane` unzooms | medium | patch | probed on tmux 3.8: the zoomed pane reports the whole window, `select-pane -t` unzooms, `-Z` keeps the zoom: the awk answers a move `the tab is zoomed`, Alt+0 and Enter use `select-pane -Z`; tests added, mutants Q2 and Q4 killed |
| blind, edge-case: a split tmux refuses (no room) is silent | medium | patch | `no room to split` through `display-message`; the keys test splits on until it is refused; mutant Q3 killed |
| edge-case: the pane chosen to take the keyboard exits between the list and the command, `select-pane` fails and the kill never runs | low | reject | a lost race leaves the tab as it was: nothing is killed that nobody chose; a fallback `kill-pane` would kill a pane the user did not pick |
| edge-case (low confidence): a killed first work pane gives its cells to the sidebar | false | reject | probed before the helper was written and again in `tabrail-panes-test` (first, middle, last of two and three, both directions, bar and slot): the sidebar, `@sidebar_width` and the bar are as before |
| edge-case: `k` in the menu is tmux's vi key for Up | false | reject | an entry's own key comes first in tmux's menu code; the real menu file was driven (`k` opens the prompt; `g` and `x` were entry keys already); `tabrail-panes-menu-test` pins it |
| edge-case, blind: AGENTS.md says the keys are listed in the menu's comment line with the others | low | patch | reworded: named in the comment line, the others listed in AGENTS.md |
| blind: the table's `x` closes with no confirmation and the table never times out | medium | reject | the frozen text: the menu's entry confirms ("the menu's own confirmation"), the table's `x` "closes and stays"; one reading, and a table is entered on purpose; named in the report for the spec owner's veto |
| blind: menu `k` (close) and table `k` (up), menu `x` (close tab) and table `x` (close pane) mean different things | low | reject | the table's keys are the frozen text's and the menu's must be plain letters no entry uses; the menu's `k` asks before it acts |
| blind: the close prompt shows the pane index (the sidebar is 0) and is asked before the refusals | low | patch | the prompt reads `close this pane? (y/n)` (vmConfig); asking before refusing costs one key in a case the message explains, not changed |
| blind: the menu change is in another repo and not live; the public README says there is no prefix and gives no sample bind | medium | patch | README says how to bind the table and a split without vmConfig's menu; the CHANGELOG go-live names the vmConfig pull and the reload |
| blind: the dashboard answers a move `the dashboard is not split`, though it has panels with keys of their own | low | reject | the frozen text names that message for every action; the panels' keys are Alt+e and the arrows (README) |
| blind: Alt+0 never moves the keyboard in the current tab | medium | reject | by the peer's direction (the pane is selected after `select-window`); with no window change nothing moves, as before: a tradeoff named in the report, a small change in `tabrail-jump` if wanted |
| blind: the README files row of `tabrail.tmux` and AGENTS' test list do not name the new file and test | low | patch | both name `tabrail-panes.tmux` and `tabrail-jump-pane-test` now |
| blind: the awk-apostrophe warning in AGENTS applies to inline awk, not to `tabrail-panes.awk` | low | patch | reworded: it is `tabrail-jump`'s inline awk that has the trap (and where one was hit) |
| blind: two test names say none for two after the winner rule | low | patch | renamed in `model/tests.rs` and `record/tests.rs` |
| blind: field 28 is a bare literal in five places | low | patch | `model::MULTI` with a compile-time check of the field's name; tab.rs and the tests use it (`tabrail-jump`'s `$11` is the awk's own column) |
| blind: `claude_any` equals `!claude.is_empty()`, `is_pane` copies `is_id` | low | reject | one place sets both; a shared helper for two three-line predicates is more code than it saves |
| blind: the test pins widths and heights (`B@0,32 120x4`), the lint's `sed` cuts at a `#`, `r+=` is never initialised | low | reject | the numbers are the defaults the other tests pin too; mutants P8 and P11 are killed by behaviour, not by the lint; `r` starts unset, which `+=` reads as empty |
| blind: a split of an ssh pane opens a local shell in the local folder | low | patch | one clause in the README bullet |
| blind: the README says nearest, most cells; the awk takes the nearest first, then the most cells | low | patch | README says what the awk does |
| spec owner's review: the awk's tie of two equally near panes (the most shared cells) is pinned by no test (mutant `ov < bo` survived) | medium | patch | `tabrail-panes-test-keys`: a real-server layout (first and a taller second beside the third, the second after the first in the window's order: `left` goes to the second) and the same on synthetic panes; mutants P14 (fewer cells) and P15 (the first in order) killed |
