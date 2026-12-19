---
title: 'Walk the tab list from the keyboard'
type: 'feature'
created: '2026-12-18'
status: 'done'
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
- [x] `tabrail-nav` (+ a sourced helper file if it passes 100 lines), `tabrail-keys.tmux`, one source line in `tabrail.tmux`.
- [x] `test/tabrail-nav-test` (+ `-keys`): the order against the sidebar rows, every key through the outer server, the table, fold, the ends, the dashboard.
- [x] `~/Dev/vmConfig/tmux-menu.conf` entry `s`; `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given groups, a subgroup, a folded group, an unknown-group tab, Default and a dashboard, then Alt+Down and Alt+Right visit exactly the tabs and groups the sidebar draws, in its order, with no mouse event; the unknown tab and the dashboard are never targets.
- Given the `sidenav` table, then `↓ ↓ h Esc` moves two tabs and one group back and leaves; Space folds the current group; a stray key leaves and reaches no pane.
- Given the perf test at 75 tabs, then the figures are no worse than main's (no hook was added).

## Verification

**Commands:**
- `./test/tabrail-nav-test`, `tabrail-jump-test`, `tabrail-tree-test`, `tabrail-subgroup-test`, `tabrail-nest-test`, `tabrail-groups-keep-test`, `tabrail-folder-test`, `tabrail-dash-test`, `tabrail-dash-arrows-test` (no bare arrow in the root table), `tabrail-perf-test 5 75`, one at a time, `sha256sum` of her groups file around each -- expected: no FAIL.

**Check (for Lynn, in the CHANGELOG):** reload (Ctrl+Space `r`), then press Alt+Down in a Claude tab: if it moves down the group, the direct keys reach tmux; if nothing happens (Konsole, xrdp, or Claude Code takes the key) use Ctrl+Space `s`, and rebind the four keys in `tabrail-keys.tmux`'s copy in her `tmux.conf`.

## Implementation Notes

- **Process:** built inline from the spec; the order was proven against the sidebar before anything else (a walk compared with `capture-pane`); three read-only reviewers (blind, edge-case, verification-gap), one of which replayed the awk against a model of `src/draw/tree.rs` over 2,900 random cases (no mismatch); the vmConfig menu entry merged as vmConfig #64 and checked once by hand on a throwaway server that sources the real `tmux-menu.conf`: Ctrl+Space `s` shows the entry and the message, `Down Down Right Left` walk, Escape leaves, Space folds. Mutations of the helper (the race, landing in a folded group, in an empty one, the dashboard as a tab, a fold set ignored, a fold name split, a session filter, `Alt+Up`, `@dash 0`, Default's fold, the message escape, a root-bound key staying in the table) each make `tabrail-nav-test` fail.
- **Files:** `tabrail-nav` (26 lines: one `list-windows -a` with the window, `@dash`, `@group` and the global `@sidebar_fold`, `tabrail-groups tree`, at most one `select-window`), `tabrail-nav.awk` (43: the order and the move), `tabrail-keys.tmux` (29: four root keys, the table `sidenav`), `tabrail.tmux` +3 lines (the source line; 115 lines), `test/tabrail-nav-test` and `-keys` (82 and 28 lines), README, AGENTS.md, CHANGELOG; the menu entry is in vmConfig.
- **The order** is `src/draw.rs`'s and `draw/tree.rs`'s: the groups file's lines in order with Default last, a group shows while it or a group below it holds a tab, a folded group hides its subgroups and its own tabs, a group's own tabs in window order above its subgroups. A group key lands on the first tab of the next or previous group that is drawn, not folded and has a tab of its own; timers never change a landing (a group shown by a timer has no tab). From a tab in no group the next goes to the first group.
- **Deviations from the frozen text:** (1) `run-shell` without `-b`, as Alt+0: with `-b` two keys in one `send-keys` read the same stale `#{window_id}` and a move is lost (a mutation of the test shows it); (2) the helper takes the client's name as an optional last argument for the message (a `display-message -c`); (3) the one `list-windows` is `-a` with the session id, so the awk keeps to the session of the current window; (4) the table's message while in it is part of the vmConfig menu entry, as the story says; (5) a key bound in the root table (an Alt+arrow, Alt+0) leaves the table and does its job there, only a key bound nowhere is dropped (the story's "any other key leaves and is dropped" holds for a stray key, and no key reaches a pane).
- **Limits, not built:** `fold` toggles the current tab's own group even when that group is hidden under a folded ancestor (nothing changes on screen), and a group key never lands on a folded group, so a folded group is left and unfolded only by the mouse or Alt+digit (the story's assumption); a window linked into two sessions counts in both; a groups file with a repeated group name or an NBSP-indented line reads differently in the awk and in Rust (a malformed file); whether Alt+arrows reach tmux on her terminal is the CHANGELOG `Check:`.
- **Perf (`tabrail-perf-test 5 75`, nothing else running, no hook added):** 5 tabs switch 10 ms (max 25), reader 24 ms, idle 0.08%; 75 tabs switch 28 ms (max 36), reader 37 ms, idle 0.65%, pss 52.4 MiB; the release tip earlier: 75 tabs switch 28 to 30 ms, idle 0.65 to 0.70%.
- **Her groups file** was never read by a test: a synthetic one (`grp-a`, …), and its sha256 was the same around every test run.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a folded parent over subgroups, a folded subgroup, depth 2 and a multi-name fold were untested (gap: high) | high | patch | a depth-2 subgroup in the fixture, two fold walks (`grp-a|grp-e`, `grp-a1|grp-c|grp-e1`) each equal to the sidebar's rows |
| the table's arrows were never shown to stay (the test re-entered before each), `Up` never moved up (gap) | medium | patch | one entry, `Down Down Up Right Left`, `j j k l h k`, and the story's `Down Down h Escape` in one go |
| `tab -1` never moved mid-list (gap) | medium | patch | Alt+Up from the third tab |
| two sessions: no test (gap) | medium | patch | a second session with the same groups; its moves stay in it |
| quick presses only for Alt+Down (gap) | medium | patch | Alt+Right twice and two keys in the table in one `send-keys` |
| nothing asserted no Shift, no bare arrow, no hook (gap) | medium | patch | the root table holds exactly the four Alt+arrows; the key file has no `set-hook` and no Shift |
| messages for the dashboard and an unknown group's Alt+Left, Space on the dashboard (gap) | low | patch | each says `no group here`, nothing folds |
| a key leaking into a pane checked once; no pane in a mode (gap) | low | patch | checked at the end too, and no pane in a mode |
| `fold` of a subgroup and of a Default tab untested (gap) | low | patch | both fold by their own name and unfold again |
| the groups file was in alphabetical order, `@dash 0` untested (gap) | low | patch | `grp-b` first; a tab with `@dash 0` is a tab |
| `display-message` took a group name as a format: `C#`, `a%H`, `x#(cmd)` (blind, edge) | medium | patch | `#` and `%` doubled; a group named `grp-q#S%d` shows as it is |
| `dir` and the verb were not validated: `tab 2`, `group 0`, a bogus verb moved something (edge) | low | patch | only `tab`/`group` with 1 or -1, and `fold`; a test |
| `fold` came from the last window's line, not the current one's (blind) | low | patch | read from the current window's line |
| from the dashboard with no group drawn `group 1` said `last group` (edge) | low | patch | `no group drawn` |
| "any other key leaves and is dropped" is false for a key bound in the root table (blind) | low | patch | the docs say so; a test with Alt+Down in the table |
| AGENTS.md's awk example (`name[ng++]`) was wrong (blind) | low | patch | `name[ng]` with `ng` unset |
| my walk could loop for ever on a regression (found by a mutation) | medium | patch | bounded to 20 steps |
| `fold` of a hidden group is invisible; no keyboard way back to a folded group (blind, edge) | low | document | the story's assumption; the notes |
| a window linked into two sessions counts in both; a repeated group name or an NBSP in the file; a tab in `@group` (edge, blind) | low | reject | malformed or unused input |
| the Ctrl+Space entry itself is not in the test (it is in vmConfig, private) (gap) | low | document | checked by hand on a throwaway server with the real menu file |
| "pressed in btop": no test (gap) | low | document | a root binding is taken by tmux before any pane; the logging pane stands in |

