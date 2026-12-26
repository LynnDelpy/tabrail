---
title: 'tabrail-menu, the sections and Ctrl+Space'
type: 'feature'
created: '2026-12-26'
status: 'ready-for-dev'
baseline_commit: '6d7158b'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-tabrail-menu/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the Ctrl+Space menu is one flat list in vmConfig, tabrail's actions mixed with hers, no headings (SPEC CAP-1, CAP-4).

**Approach:** `tabrail-menu CLIENT PANE` (bash) builds a `display-menu` in the sections Chat (empty here: story 3), Tabs, Panes, Dashboard, tabrail and, where `@tabrail_menu_extra` names a file, Tools (that file's entries, in `display-menu` item syntax, one per line; a missing or unreadable file is no section). A heading is a greyed entry (`-` prefix). Each entry of today's menu keeps its letter and its command; the tabrail section adds the settings page (`tabrail --settings`, story 1 of the gate), restart the sidebars and reload the config (with the `tabrail-tmux restart` that `r` runs today); keys help is story 2. The menu opens over the current pane (`-x R -y P` as today) and costs at most three tmux calls. A test fails when two entries share a letter. `tabrail.tmux` is over 100 lines: at most one `source-file` line more, and none if the script needs none (vmConfig's binding calls the script).

## Boundaries & Constraints

**Always:**
- Today's letters and commands are kept (g o f w t Tab d n z s c m x y e r v b k p, C-Space sends the key on); a close keeps its confirm; new letters are plain.
- Her own tools never appear in this repo: the test's Tools file has synthetic entries.
- Files under 100 lines; bash, tested on a throwaway server through the outer server's Ctrl+Space, one test at a time, her groups hash around each; README, AGENTS.md (`@tabrail_menu_extra`), CHANGELOG with a `Check:` bullet that includes the vmConfig change she makes (the binding line and moving her entries into a file).

**Never:** edit her `tmux-menu.conf`; bind a prefix key; a daemon; a redraw of the sidebar.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Open | Ctrl+Space through the outer server | headings Tabs, Panes, Dashboard, tabrail (and Tools) | N/A |
| Letters | each of today's letters | the command today's menu runs | N/A |
| Duplicate | two entries with one letter | the test fails | N/A |
| Tools | `@tabrail_menu_extra` names a file of 2 entries | a Tools section with them | file missing: no section |
| No option | option unset | no Tools heading | N/A |
| Twice | Ctrl+Space in the menu | the key reaches the pane | N/A |
| Over the pane | the menu's place | over the current pane, not the sidebar | N/A |

</frozen-after-approval>

## Code Map

- vmConfig `tmux-menu.conf` (read only: the 20 items), `tabrail.tmux`, `tabrail-keys.tmux`, `tabrail-jump`, `tabrail-move`, `tabrail-panes`, `tabrail-dash`, `tabrail-tmux`; AGENTS.md's key pitfalls (root table, never prefix; a key driven through the outer server).
- Tests: `test/tabrail-menu-test` and, if the test lib is full, a sibling file.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-menu`, the sections, the Tools file, the letter check, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row of the matrix, then the menu's items (read with `display-menu`'s own output through a test hook, or the captured screen).
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-menu-test`, `cargo test`, `test/tabrail-reader-test`, `test/tabrail-nav-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
