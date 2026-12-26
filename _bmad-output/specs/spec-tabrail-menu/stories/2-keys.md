---
title: 'The keys page'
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

**Problem:** tabrail's keys are spread over five tmux files, the dashboard's own readers and the menu; none lists them, so a key can be added and never found (SPEC CAP-3).

**Approach:** one file, `tabrail-keys.list` (group, key, what it does, and where it lives: `tmux` for a binding, `pane` for a key a panel's program reads, `menu` for a menu letter), read by `tabrail-keys-page` (a popup in the style of `tabrail-name`, grouped, scrollable with the wheel and j/k, `q` leaves) and by the menu's `?` entry (story 1) and a key. The README's key table is generated from the same file or checked against it. A test builds a throwaway server from the sourced tmux files and compares: every `tmux` row has a binding in `list-keys` and every tabrail binding in `list-keys` has a row; `pane` rows are not looked up (a program reads them), `menu` rows against `tabrail-menu`'s letters.

## Boundaries & Constraints

**Always:**
- The file is the only list; a key added without a row fails the test, a row without a key too.
- The page draws without the sidebar and without a tmux call per redraw; wide characters measured as `width.rs` does.
- Files under 100 lines; `test/tabrail-keys-test` on a throwaway server, one test at a time, her groups hash around each; README, AGENTS.md (the file, the rule that a new key gets a row), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** read her real tmux config; list a key that is hers (lazygit's), only tabrail's.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Page | `?` in the menu | a popup with every group and its keys | N/A |
| Drift, binding | a `bind` with no row | the test fails and names it | N/A |
| Drift, row | a row with no binding | the test fails and names it | N/A |
| Pane keys | the dashboard's arrows | listed, not looked up | N/A |
| Menu letters | a letter not in the menu | the test fails | N/A |
| Small pane | a popup of 10 rows | scrolls, nothing wraps | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-keys.tmux`, `tabrail-mouse.tmux`, `tabrail-panes.tmux`, `tabrail-dash.tmux`, `tabrail.tmux`, `src/input/keys.rs`, story 1's `tabrail-menu`, `tabrail-name`, `tabrail-move`, `src/width.rs`.
- Tests: `test/tabrail-keys-test`.

## Tasks & Acceptance

**Execution:**
- [ ] The list file, the page, the `?` entry and a key, the drift test, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the test's verdict and the page's text.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-keys-test`, `test/tabrail-menu-test`, `cargo test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
