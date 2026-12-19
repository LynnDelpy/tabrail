---
title: 'Split, close and move between panes from the keyboard'
type: 'feature'
created: '2026-12-19'
status: 'ready-for-dev'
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
- [ ] `tabrail-panes`, `tabrail-panes.tmux`, `tabrail.tmux` (one line)
- [ ] `test/tabrail-panes-test` (+ `-keys`)
- [ ] vmConfig `tmux-menu.conf` -- entries (own branch and PR, last)
- [ ] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a work tab, when the menu entries and the table split, move and close, then each action does it and the sidebar, the reader strip, `@sidebar_width` and the other tabs are exactly as before.
- Given a dashboard tab or the last pane, then a message and no change.

## Verification

**Commands:**
- `test/tabrail-panes-test`, `tabrail-nav-test`, `tabrail-split-test`, `tabrail-reader-test`, `tabrail-dash-grow-test`, then every `test/*-test`, one at a time; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf` -- expected: no FAIL.
