---
title: 'A panel takes the whole page'
type: 'feature'
created: '2026-12-16'
status: 'draft'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The small CI panel holds a few rows; "one page for all running CI" needs every run on screen (SPEC CAP-5).

**Approach:** A click into a panel gives it the whole dashboard page next to the sidebar, with the keyboard and a back mark in its top row; Esc or a click on the back mark restores the layout. The CI panel grown scrolls all its runs.

## Boundaries & Constraints

**Always:**
- The sidebar stays: tmux zoom hides every other pane, so panes are resized instead; no pane outside the dashboard tab changes size, the reader bar included, and `@sidebar_width` is never written.
- The other panels' state (btop's, the agents' rows) is as before when the layout returns; they need not be redrawn meanwhile.
- A click into a pane gives it the keyboard as tabrail-mouse.tmux does for corners; a hook guards its work by a format (AGENTS.md).
- New option names (`@dash_big`) into AGENTS.md; tests on throwaway servers only.

**Never:** a second page for CI (see Open Questions); a change to btop's own keys.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Grow | click into the CI panel, 40 fake runs | panel fills the page, scrolls all 40 | N/A |
| Back | Esc, or the back mark | layout as before | N/A |
| Another panel | click while one is grown | the grown one goes back first | N/A |
| Leave | tab switch while grown | the page is back in layout on return | N/A |
| Resize | terminal resized while grown | still fills the page | N/A |

</frozen-after-approval>

## Open Questions

- Is the CI page separate from the dashboard or the CI panel grown -- options: grown panel (this story, no new tab) / a tab of its own (a second tab, its own key, more to rebuild after a restore) (SPEC question 4).
- Which key or click gives a panel the page, if not a plain click (btop reads clicks itself).

## Code Map

- `tabrail-reader-size`, `tabrail-reader` -- how the reader bar grows by `resize-pane` and keeps every width.
- `tabrail-corner-big`, `tabrail-corner-keys` -- a pane that grows on a click and shrinks back on a click elsewhere.
- `tabrail.tmux` -- `window-pane-changed[50]`, the hook that tells a corner to grow; `tabrail-mouse.tmux`.
- Story 4's CI panel; story 1's `tabrail-dash`.

## Tasks & Acceptance

**Execution:**
- [ ] answer the open questions.
- [ ] `tabrail-dash` -- `grow` and `shrink` by resizing; `@dash_big` marks the grown pane.
- [ ] the panel programs -- the back mark, Esc, scrolling in the grown CI panel.
- [ ] `test/tabrail-dash-grow-test` (new), `README.md`, `AGENTS.md`.

**Acceptance Criteria:**
- Given 40 fake runs, then the small CI panel shows what its rows hold and `+N more`; clicked, it fills the page and scrolls all 40.
- Given Esc, then the layout is back, the other panels unchanged, and no pane outside the dashboard tab has another size.

## Verification

**Commands:**
- `./test/tabrail-dash-grow-test`, `tabrail-reader-test`, `tabrail-bar-test`, one at a time -- expected: no FAIL.
