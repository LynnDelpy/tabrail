---
title: 'Walk the tab list from the keyboard'
type: 'feature'
created: '2026-12-18'
status: 'in-progress'
baseline_commit: '8abb7e86e93cb0fc15d96fa044dbfd57ba83b213'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-sidebar-keys/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Moving through the sidebar's tabs and groups takes the mouse; Lynn wants it from the keyboard (SPEC CAP-1 to CAP-3).

**Approach:** Four Alt-arrow root keys (tab up/down inside the group, group left/right) and a key table `sidenav`, entered from the Ctrl+Space menu, with plain arrows, `j k h l` and Space for fold. One bash helper computes the order the sidebar draws; a test proves it equals the sidebar's rows.

## Boundaries & Constraints

**Always:**
- The helper `tabrail-nav` (new; `tabrail-nav tab -1|1`, `group -1|1`, `fold`, each with the current window id) looks with one `tmux list-windows -F '#{window_id} #{window_index} #{@group} #{@dash}'` plus `tabrail-groups tree` (depth, name and icon in file order, `tabrail-groups:105-108`) and `#{@sidebar_fold}`, and moves with at most one `select-window` (`tabrail-jump:9-10` is the model). Fold is `tabrail-act fold GROUP` (`tabrail-act:27-34`, the same toggle a header click makes through `src/drag.rs:79-86`).
- **The order is the sidebar's, not `window_index`'s:** groups in the groups file's order with Default last (`src/groups.rs:105`); a group is drawn only if it or a subgroup has a tab (`draw.rs:70-72`, `draw/tree.rs:29-37`); a folded group's subtree is hidden (`tree.rs:37`); inside a group its own tabs in index order, above its subgroups (`draw.rs:85`); a tab whose `@group` is not in the file is never drawn (`draw.rs:70,85`) and is skipped; the dashboard (`@dash`, the pinned row of spec-dashboard story 8) is in no group; reader, slot, sidebar and corner panes are not tabs (`model.rs:48`). An empty `@group` is Default (`model.rs:55`).
- Tab keys move inside the current tab's own group (a subgroup's tabs are another group); no wrap; at an end a one-second `display-message` (`first tab of GROUP`, `last tab of GROUP`). Group keys land on the first tab of the next or previous group that is drawn and not folded (a folded group is skipped, tab keys still work inside one); from the dashboard `group 1` goes to the first group, the others do nothing with a message. Switching is `select-window`; nothing else changes.
- The keys live in a new `tabrail-keys.tmux` sourced by one line in `tabrail.tmux` (112 lines already): `bind -n M-Up`, `M-Down`, `M-Left`, `M-Right` run `tabrail-nav` through `run-shell -b` with the window id (a format expanded only when the key fires: no per-keypress cost); the table: `bind -T sidenav Up|k tab -1`, `Down|j tab 1`, `Left|h group -1`, `Right|l group 1`, `Space fold`, each ending in `switch-client -T sidenav` so it stays, `Enter`, `Escape`, `q` leave, and any other key leaves (tmux drops it). Entering: `switch-client -T sidenav` as a Ctrl+Space menu entry `s` in `~/Dev/vmConfig/tmux-menu.conf` ("sidebar keys", beside the dashboard entries; its own `lde/` branch, commit, push, `gh pr create`, `gh pr merge --merge`, `git switch main && git pull --ff-only`, end on main; never touch her uncommitted `tabrail-groups.conf`). A display-message while in the table names the keys; a test checks the table works on a server with `prefix None` and drives every key through the outer server (`o send-keys -t o M-Down`, `tabrail-jump-test:26`).
- No Shift binding anywhere (Claude Code's text selection), no bare key in the root table; the four Alt keys may be rebound by her in `tmux.conf` after tabrail.tmux; they send nothing to the pane (no `send-keys` fall-through is needed: they have no meaning in a shell).
- **Test the order against the sidebar:** on a throwaway server with a groups file of three groups (one with a subgroup, one folded), tabs in each, a tab of an unknown group, a Default tab and a dashboard, walk `tab 1` and `group 1` through everything and compare the sequence of tab names with the rows `tmux capture-pane` reads from the sidebar (the drawn order), so bash and Rust cannot drift apart. A synthetic groups file only (`grp-a`, `grp-b`, …); never her `tabrail-groups.conf` (sha256 before and after each run).
- README (the keys, the table, the order rule), AGENTS.md (the table name `sidenav`, the new files), CHANGELOG.md line and `Check:`; files under 100 lines.

**Never:** a Shift binding; a Rust change to the sidebar's drawing; a hook or anything on a tab switch; a cursor apart from the current tab; reordering a tab; touching Alt+0, Alt+1..9 or the mouse bindings.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Down in a group | Alt+Down on tab 2 of 4 | tab 3 of that group (sidebar order) | N/A |
| End | Alt+Down on the last tab | stays, message `last tab of GROUP` | N/A |
| Subgroup | Alt+Down on the last own tab of a parent | stays: the subgroup is another group | N/A |
| Next group | Alt+Right | first tab of the next drawn, unfolded group | folded and empty groups skipped; none: message |
| Fold | Space in the table | `@sidebar_fold` toggled for the current tab's group, the sidebar redraws | N/A |
| Unknown group | tab whose `@group` is not in the file | never a target; as current: tab keys say so | N/A |
| Dashboard | Alt+Right from it | first tab of the first group | the others: message |
| Table | Ctrl+Space `s`, `↓`, `↓`, `h`, Esc | two tabs down, one group back, out of the table | any other key leaves and is dropped |
| Hidden | the key pressed in btop | tmux takes the key first (root table): works | N/A |

</frozen-after-approval>

## Code Map

- `src/model.rs` (:45-64 tabs in window_index order, :48 skips non-tabs, :55 Default), `src/groups.rs` (:94-105 the file's format and Default last), `src/draw.rs` (102: :68-72 header and group filter, :85 own tabs in index order) and `src/draw/tree.rs` (:29-37 which groups show, folded subtree hidden, :54 indent): the order to reproduce. `tabrail-groups` (:105-108 `tree`: depth, name, icon), `groups.conf.example:10-12` (a line is name, `#rrggbb`, icon, folders; indent is the depth), `~/Dev/vmConfig/tabrail-groups.conf` is hers (37 groups, depth up to 2: never read it into a test).
- `tabrail-act:27-34` (`fold GROUP`: toggles `@sidebar_fold` and refreshes, three tmux calls; the option is global and shared by every session; a subgroup keeps its own fold, README:40); `src/frame.rs:40,66` (`@sidebar_fold` names joined by `|`); `src/drag.rs:74-86`.
- `tabrail-jump` (:9-10, :23-28: one call to look, at most one to move; it orders by Claude state, not position), `tabrail.tmux` (:26 `M-0` run-shell, :107 sources `tabrail-dash.tmux`, :50 and :67 guards), `tabrail-dash.tmux` (49: the model of a sourced key file, `if -F "#{@dash}"` pass-through shows how a key is forwarded), `tabrail-mouse*.tmux`.
- `~/Dev/vmConfig/tmux.conf:41-49` (M-1..M-9 select by index), `:55-58` (copy-mode M-Up only), `tmux-menu.conf` (the Ctrl+Space `display-menu`; entries `d`, `n`, `z` added for the dashboard).
- Tests: `test/tabrail-jump-test` (:26 `o send-keys -t o M-0`, `o`/`t` servers `test/tabrail-test-lib:22-23`, `serve`/`inner` :93-103), `tabrail-tree-test` (:34 sets `@sidebar_fold`), `tabrail-subgroup-test`, `tabrail-nest-test`, `tabrail-groups-keep-test`, `tabrail-folder-test`: neighbours; no test drives `tabrail-act fold` directly.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-nav` (+ a sourced helper file if it passes 100 lines), `tabrail-keys.tmux`, one source line in `tabrail.tmux`.
- [ ] `test/tabrail-nav-test` (+ `-keys`): the order against the sidebar rows, every key through the outer server, the table, fold, the ends, the dashboard.
- [ ] `~/Dev/vmConfig/tmux-menu.conf` entry `s`; `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given groups, a subgroup, a folded group, an unknown-group tab, Default and a dashboard, then Alt+Down and Alt+Right visit exactly the tabs and groups the sidebar draws, in its order, with no mouse event; the unknown tab and the dashboard are never targets.
- Given the `sidenav` table, then `↓ ↓ h Esc` moves two tabs and one group back and leaves; Space folds the current group; a stray key leaves and reaches no pane.
- Given the perf test at 75 tabs, then the figures are no worse than main's (no hook was added).

## Verification

**Commands:**
- `./test/tabrail-nav-test`, `tabrail-jump-test`, `tabrail-tree-test`, `tabrail-subgroup-test`, `tabrail-dash-test`, `tabrail-perf-test 5 75`, one at a time, `sha256sum` of her groups file around each -- expected: no FAIL.

**Check (for Lynn, in the CHANGELOG):** reload (Ctrl+Space `r`), then press Alt+Down in a Claude tab: if it moves down the group, the direct keys reach tmux; if nothing happens (Konsole, xrdp, or Claude Code takes the key) use Ctrl+Space `s`, and rebind the four keys in `tabrail-keys.tmux`'s copy in her `tmux.conf`.
