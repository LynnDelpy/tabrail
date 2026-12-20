---
title: 'Split, close and move between panes from the keyboard'
type: 'feature'
created: '2026-12-19'
status: 'in-review'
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
- **The table `panes`** has no confirmation on `x`: the frozen text says the menu's entry confirms ("the menu's own confirmation like close tab") and the table's `x` "closes and stays"; a table is entered on purpose. The menu's `k` asks `close pane N? (y/n)`. `v` and `|` split side by side (`|` needs AltGr on her layout, `v` does not), `-` stacked, Enter, Escape and `q` leave, any other key leaves and is dropped, one bound in the root table does its job (tested with F9). No root key (`list-keys -T root` unchanged; a test pins that the file binds none).
- **`tabrail.tmux`**: one `source-file` line, and the comment above the keys' line extended in place: no comment line of its own, 116 lines (was 115).
- **Limits, documented.** (1) A tab shown with its reader bar always: a close or split in a tab with a slot is proven by calling the helper for a tab not shown; the keys act on the shown tab. (2) A zoomed window: tmux's own rule applies to `split-window` (it unzooms). (3) With two equal neighbours the first in the window's order wins, not the one last used (tmux's `select-pane -R` remembers). (4) A pane id that is not `%N` or a window id not `@N` makes the helper exit silently. (5) Alt+0 and Enter never name a pane for a tab of one pane. (6) A `jump_pane` of a window whose Claude panes the flag names wrongly is the first one, not the one most urgent.
- **Verification:** VERIF

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
