---
title: 'A panel takes the whole page'
type: 'feature'
created: '2026-12-16'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The small CI panel holds a few rows; "one page for all running CI" needs every run on screen, and the page must work without the mouse (SPEC CAP-5, CAP-6).

**Approach:** A grow key (a tmux binding guarded by `#{@dash}`, also working while btop has the keyboard) or a click into a panel gives it the whole dashboard page next to the sidebar, with the keyboard and a back mark in its top row; the grow key again, `Esc` or a click on the back mark restores the layout. The CI panel grown scrolls all its runs. The CI page is the grown CI panel, not a second tab.

## Boundaries & Constraints

**Always:**
- The sidebar stays: tmux zoom hides every other pane, so panes are resized instead; no pane outside the dashboard tab changes size, the reader bar included, and `@sidebar_width` is never written.
- The other panels' state (btop's, the agents' rows) is as before when the layout returns; they need not be redrawn meanwhile; a panel program is told it holds the keyboard (story 1).
- A click into a pane gives it the keyboard as tabrail-mouse.tmux does for corners; the grow key is free in tmux's table, tabrail's and Lynn's config (`~/Dev/vmConfig/tmux.conf`), never a bare key in the root table; a hook guards its work by a format (AGENTS.md).
- New option names (`@dash_big`) into AGENTS.md; README, CHANGELOG.md; tests on throwaway servers only, keys with no mouse event.

**Never:** a second page for CI; a change to btop's own keys; zoom.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Grow by key | grow key with the keyboard in the CI panel, 40 fake runs | panel fills the page, scrolls all 40 | N/A |
| Grow btop | grow key with the keyboard in btop | btop fills the page | N/A |
| Grow by click | click into the CI panel | as by key | N/A |
| Back | `Esc`, the grow key, or the back mark | layout as before | N/A |
| Another panel | focus key while one is grown | the grown one goes back, the next panel has the keyboard | N/A |
| Leave | tab switch while grown | the page is back in layout on return | N/A |
| Resize | terminal resized while grown | still fills the page | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-reader-size`, `tabrail-reader` -- how the reader bar grows by `resize-pane` and keeps every width.
- `tabrail-corner-big`, `tabrail-corner-keys` -- a pane that grows on a click and shrinks back on a click elsewhere.
- `tabrail.tmux` -- `window-pane-changed[50]`, the hook that tells a corner to grow; `tabrail-mouse.tmux`; story 1's `tabrail-dash` and its focus key and hook.
- Story 4's CI panel (the 40-run test uses `test/tabrail-dash-ci-fake`).

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-dash` -- `grow` and `shrink` by resizing; `@dash_big` marks the grown pane; the grow key.
- [ ] the panel programs -- the back mark, `Esc`, scrolling in the grown CI panel, told by the hook.
- [ ] `test/tabrail-dash-grow-test` (new), `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given 40 fake runs, then the small CI panel shows what its rows hold and `+N more`; with the grow key it fills the page and scrolls all 40, with no mouse event.
- Given the keyboard in a stand-in that reads every key, then the grow key still grows it, and the same key gives it back.
- Given `Esc`, the grow key or the back mark, then the layout is back, the other panels unchanged, and no pane outside the dashboard tab has another size.

## Verification

**Commands:**
- `./test/tabrail-dash-grow-test`, `tabrail-dash-test`, `tabrail-reader-test`, `tabrail-bar-test`, one at a time -- expected: no FAIL.
