---
title: 'A panel takes the whole page'
type: 'feature'
created: '2026-12-16'
status: 'done'
baseline_commit: '12f49c5b1ef0329456a82859d74f9d8fb9e549b2'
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
- [x] `tabrail-dash` (+ new `tabrail-dash-grow`) -- `grow` and `shrink` by resizing; `@dash_big` marks the grown pane; the grow key.
- [x] the panel programs -- the back mark, `Esc`, scrolling in the grown CI panel, told by the hook.
- [x] `test/tabrail-dash-grow-test` (new), `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given 40 fake runs, then the small CI panel shows what its rows hold and `+N more`; with the grow key it fills the page and scrolls all 40, with no mouse event.
- Given the keyboard in a stand-in that reads every key, then the grow key still grows it, and the same key gives it back.
- Given `Esc`, the grow key or the back mark, then the layout is back, the other panels unchanged, and no pane outside the dashboard tab has another size.

## Verification

**Commands:**
- `./test/tabrail-dash-grow-test`, `tabrail-dash-test`, `tabrail-reader-test`, `tabrail-bar-test`, one at a time -- expected: no FAIL.

## Implementation Notes

- **Process:** implemented inline, not through the step-03 subagent: a subagent given only the spec would run the tests, which here run one at a
  time with the groups file hashed around each. The reviewers are read-only subagents that run none.
- **Grow key:** Alt+o, a root key guarded by `#{@dash}` (else `send-keys M-o`), free in her `tmux.conf` (only M-1 to M-9 and copy-mode keys),
  `tmux-menu.conf`, the loaded plugins and zsh's `bindkey -L` (o, i and r were the free letters). It works with btop holding the keyboard because
  tmux takes the key before the pane. The page's keys are in `tabrail-dash.tmux`.
- **Resize, never zoom:** `tabrail-dash-grow` (sourced by `tabrail-dash`): `grow PANE` saves `"PWxPH CW SH"` (the page's size, the CI pane's width and the
  system pane's height) in the pane option `@dash_big` and runs `resize-pane -x 999 -y 999` on the pane, each axis only where another panel shares it (a
  `-x` with no neighbour climbs to the sidebar's split, a `-y` to the reader bar's: found on a throwaway server). The others keep one row or column.
  `shrink WINDOW` resizes the system and CI panes to the saved sizes scaled by the page's size now (`select-layout` with a saved string would resize the
  window); cells of one or two (a layout restored grown) get the default sizes. `regrow` is `fill` again. `grow`, `shrink`, `regrow` and `focus` run
  under the dashboard's flock. Only dashboard panes resize: the sidebar, the reader bar, `@sidebar_width` and every other tab are untouched (tested).
- **Ways back:** the grow key (with any pane asked, a grown page goes back before anything grows); Esc and a left press on the top row of an agents or CI
  panel (`src/grown.rs`: the panel asks tmux to run `tabrail-dash shrink`, it resizes nothing); the focus key (`focus` shrinks first, then moves on); a
  press into another panel's cell (it gives back, the clicked panel holding the keyboard: btop's mouse way back); the tab shown again
  (`session-window-changed[51]`: a format guard, `run-shell -b` only when a pane has `@dash_big`, so a switch between other tabs pays one more format
  and no process); a resize while grown (`window-resized[51]` runs `regrow`).
- **Press into a panel** (`tabrail-mouse.tmux`, `MouseDown1Pane` only): a press into a dashboard panel that is not grown selects it and runs `grow`,
  and goes no further, except into the agents panel while it holds the keyboard (a press on a row shows its tab, CAP-2); any other press goes on to the
  program as before (the back mark, a row). A press into the CI or btop panel that holds the keyboard grows it, as the matrix says a click into CI does.
- **Esc:** `input/keys.rs` could never deliver a lone ESC (a read that left one unfinished was dropped at the next read). `input/pump.rs` takes the bytes from
  a thread and turns an ESC that nothing follows within 50 ms into `Key::Esc`; unfinished junk is dropped as before. tmux holds an Esc `escape-time` first.
- **Panels:** both ask `display -p -t PANE '#{pane_width} #{pane_height} #{?@dash_big,1,0}'` (one ask, as before) and, while grown, draw the back mark in the
  top row and their own rows in the rest (the CI panel scrolls all 40: `+N more` counts what is out of view); an agents click row is offset by the mark.
  Both are drawn at one-cell sizes without a panic (unit-tested at 0x0 to 3x1).
- **btop:** grown it has the rows of the page (over 24), is not respawned (the system hook compares the program with `window_active`, neither changes), is told
  nothing, and keeps Esc, `x` and every other key as its own (the story's Never). The frozen text asks for Esc and a back mark on every grown panel and for
  no change to btop's keys: read as the Never wins, btop has no mark and goes back by the key, the focus key, a press into the strip of another panel or a
  tab switch. Reported to the orchestrator (deferred).
- **Tests:** `tabrail-dash-grow-test` (+ `-more`, 37 checks): the matrix rows, with `window_layout` equality (minus which pane was last used) for "layout as
  before", the scaled sizes to the cell after a resize, a closed neighbour, a panel gone; `tabrail-dash-system-test`'s hook check now allows the one
  `run-shell -b`. Unit tests: `input/pump`, `grown` (the pure `split`), the one-cell screens.
- **Left:** see `deferred-work.md` (a resurrect save while grown, a quick second press, btop's back mark, the first frame of a returned page and the one-cell
  panels' work).

## Review Triage Log

Three layers (blind, edge-case, verification-gap) on one diff (the story file left out, as the claims go to the edge-case layer alone); every finding
has one row, grouped by root cause; "patch" is done in this branch. No intent_gap or bad_spec: btop's Esc is the one place the frozen text pulls two ways
(a back path by Esc, and no change to btop's keys) and it has one reading, the Never clause, so it is patched around and reported to the orchestrator.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `fill` and `shrink` resize along an axis with no neighbour (CI or agents closed: `-x` climbs to the sidebar's split; system alone: `-y` to the reader bar's) (blind, edge) | medium | patch | `fill` passes `-x` and `-y` only where another panel shares the axis, `shrink` resizes a pane only with its neighbour there; e2e: CI gone, agents grown, the sidebar, `@sidebar_width` and the bar's 4 rows unchanged |
| `grow`, `shrink`, `regrow` run in parallel (a hook's `run-shell -b` shrink and a key's grow): `@dash_big` unset while the layout is grown, or the grown sizes saved as the way back (blind, edge) | medium | patch | `lock` (the dashboard's flock) in front of focus, grow, shrink and regrow; `toggle` keeps its own |
| a layout saved grown (resurrect), or a grown pane that closes, leaves one-cell panels and `grow` saves those as the way back (blind, edge) | medium | patch/defer | cells of two or fewer take the default sizes (`dflt`) as the way back, so Alt+o twice repairs it; a malformed `@dash_big` falls back to them too; the restore itself and an unasked repair are in `deferred-work.md` |
| `shrink` unsets `@dash_big` before the resizes and returns on a bad value, leaving a grown layout with no record (blind) | low | patch | resizes first, the option last; a bad value uses the default sizes |
| `shrink` scales by the window's size (fixed sidebar and bar included) and has none of `build`'s floors (blind, gap) | low | patch/reject | scaled by the page (window less the sidebar, the sidebar's rows) and tested to the cell against the formula (120x40); the floors are rejected: tmux's own resize of the small layout has none either |
| Alt+o with the sidebar or reader bar active does nothing while a panel has the page (edge, gap) | medium | patch | `grow` gives the page back whichever pane is asked, and does nothing with none grown; e2e both |
| a press into the CI or btop panel that holds the keyboard grows nothing, though the matrix says a click into the CI panel grows it (edge claim) | medium | patch | `GROW`: any panel not grown, but the agents panel while it holds the keyboard (its rows' tab, CAP-2); e2e: a press into CI with the keyboard grows it |
| btop grown has no back mark and Esc is its own: no mouse way back (edge claim) | medium | patch/defer | a press into the one-row strip of another panel gives the page back (tested); the mark itself needs a pane over btop: deferred; reported to the orchestrator |
| a press into a one-cell panel while another has the page was untested, and what it did (swap) was not what the matrix says for another panel (blind, gap) | low | patch | `grow` gives back instead (the focus key's row: the clicked panel then holds the keyboard); e2e from CI's page and btop's |
| the agents panel's Esc and back-mark click untested; Esc, the mark and the clicks left to `leave`, which mixes decision and IO (blind, gap) | medium | patch | `split` is pure with two unit tests (not grown, release, right, drag, row 1); e2e: Esc and the mark on the agents panel |
| grown CI's Enter, a press into btop without the keyboard, a panel exiting while grown, a resize smaller than the grown size untested (blind) | medium | patch | e2e: Enter's URL on the last row, the press never reaching the stand-in, the grown panel killed, 160x46 to 120x40 |
| `shrink`'s scaling checked only with loose bounds (gap) | medium | patch | e2e computes `cw0 * pw1 / pw0` and `sh0 * ph1 / ph0` from the small layout and the page after |
| the pump's tests race a 50 ms timeout with 10 ms and 120 ms sleeps (blind, gap) | low | patch | `run` takes the wait: the tests use 300 ms with a 10 ms gap and 450 ms past |
| two sources for "the bar's rows" (`big` and `bar`) and the same block twice (blind) | low | patch | one field `bar` per panel, set from `grown::bar`, read by `leave` and the clicks; the block stays in both panels |
| `control.rs` still says only the agents panel reads keys (gap) | low | patch | reworded |
| README's mouse text and Files row, Esc's half second (tmux's escape-time first) missing where users read (blind) | low | patch | both README spots, CHANGELOG's Check, `MouseDown1Pane` loss named |
| a quick second press (SecondClick1Pane, TripleClick1Pane) is replayed into the grown layout (blind) | low | defer | only `MouseDown1Pane` has the grow branch; one row off in the agents panel; `deferred-work.md` |
| one-cell panels still run their command and asks while another has the page (blind) | low | defer | the page is shown; `deferred-work.md` |
| Esc or a click on the top row before the panel knows it is grown (edge) | low | reject | Esc reaches the pane at least tmux's `escape-time` after the key that grew it; the panel learns within the layout notification (tests read the grown screen 0.8 s after the key) |
| a lone ESC then the tail of a sequence more than 50 ms later reads as Esc (edge) | low | reject | tmux writes a key's bytes in one write and the pty hands them over together; 50 ms is the usual timeout (vim's `ttimeoutlen`) |
| "told by the hook" that it is grown: the panel polls `@dash_big`, up to a tick of lag (edge claim) | low | reject | `%layout-change` wakes both loops; the grown screen was read 0.8 s after the key in every check; no hook is needed |
| the system test's hook check is text, not a cost (gap) | low | reject | the process-unchanged assertion before it measures the effect; the text pins the shape as story 3 did |
