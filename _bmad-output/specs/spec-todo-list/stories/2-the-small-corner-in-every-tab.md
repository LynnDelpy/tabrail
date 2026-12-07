---
title: 'The small corner in every tab'
type: 'feature'
created: '2026-12-04'
status: 'in-progress'
route: 'dispatch'
review_loop_iteration: 0
baseline_commit: '4103bd9400770de57cb9b67a146dbecc6445815c'
context:
  - '{project-root}/_bmad-output/specs/spec-todo-list/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/corner-layout.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/brownfield.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The list (story 1) is a file nobody looks at.

**Approach:** Every tab shows the open list small in its top-right corner (corner-layout.md Small): a borderless tmux 3.8 floating pane on the terminal's background, dim, the 3 most important items and `+N more`, gone while the list is empty. Changes show within a second; `prefix t` hides and shows it in every tab.

## Boundaries & Constraints

**Always:** The corner pane carries its own pane option; every own-pane filter skips it (brownfield.md list), so tab rows, the sidebar's list, widths, the close-empty-tab rule, Alt+0, the reader bar and slots behave as before. Created, refreshed, hidden and shown with `-d` semantics: the active pane never changes. No tmux call added to a tab switch; an idle corner makes no tmux calls and checks the file at most once a second. It follows terminal resizes to stay in the top-right corner, above a zoomed pane too. Resurrect never brings a corner back tiled; `tabrail-tmux ensure` creates missing ones, `restart` leaves or recreates them cleanly. The hide state is global and survives `tabrail-tmux restart`.

**Never:** Grow, keys or menus (story 3); a border; a background colour; writes to the list.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Small | 1 high, 2 normal, 4 low open | Small block in every tab | N/A |
| Empty | no open item | no corner in any tab; one appears within 1 s of an add | N/A |
| Change | add from a shell; a hand edit in vim | every corner of both sessions within 1 s | N/A |
| New tab | `new-window` | it gets a corner | N/A |
| Hide | `prefix t` | no corner in any tab; again: all back, current | N/A |
| Zoom | a zoomed pane | corner above it | N/A |
| Resize | terminal 160 → 100 columns | corner at the new top-right, width per SPEC assumption | N/A |
| Own panes | tab with sidebar, corner, one work pane; that pane exits | tab closes as today | N/A |
| Narrow | window under 60 columns | corner shrinks or stays hidden, never over the sidebar | N/A |

</frozen-after-approval>

## Code Map

- `tabrail.tmux:41-46` -- `after-new-window`/`client-attached` → `tabrail-tmux ensure`; `pane-exited`/`after-kill-pane` → `reap`; `window-resized` hook (line 77) for repositioning.
- `tabrail-tmux:64,80` -- restart kills slots; close rule on `@sidebar@reader@reader_slot`.
- `src/main.rs`, `src/model.rs`, `src/width.rs`, `tabrail-act`, `tabrail-jump`, `tabrail-reader*`, `tabrail-slot`, `tabrail-test-lib` -- own-pane filters (brownfield.md).
- `tabrail-slot`, `src/shown.rs` -- idle patterns that cost no tmux calls.
- `~/Dev/vmConfig/tmux.conf:90` `@resurrect-processes` -- how slots and sidebars come back.
- `tabrail-perf-test` -- tab switch timing; `tabrail-reader-test`, `tabrail-slot-test` -- regressions to rerun.

## Tasks & Acceptance

**Execution:**
- [x] corner program (Rust bin or script, std only) -- renders the Small block from `tabrail-todo list` data, checks the file's mtime once a second -- CAP-1, CAP-8
      (`tabrail-corner run` + `tabrail-corner-draw`; `bash -nt` against a stamp and a fifo tick, so an idle corner neither forks nor calls tmux. `tabrail-corner watch`, one per tmux server, makes the corners again once the list stops being empty: with no corner pane left nothing else polls the file)
- [x] `tabrail-tmux`, `tabrail.tmux` -- ensure/reap/restart/resize place corners per tab; `prefix t` toggles a global option and corners follow -- CAP-7
- [x] own-pane filters -- skip the corner's option -- constraint
      (`@corner` in `src/main.rs`, `src/model.rs`, `tabrail-act`, `tabrail-jump`, `tabrail-tmux` reap, `tabrail-test-lib`; `tabrail-mouse.tmux` also keeps a press into a corner from moving the keyboard there)
- [x] `tabrail-corner-test` -- the matrix on a throwaway server with a temp list
- [x] `README.md`, `AGENTS.md` -- corner, option names, `prefix t`, resurrect line

**Acceptance Criteria:**
- Given `tabrail-perf-test` before and after, then the tab switch time does not grow.
- Given `tabrail-reader-test`, `tabrail-slot-test`, `tabrail-jump-test`, then all pass unchanged.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no new warnings
- `./tabrail-corner-test`, then `./tabrail-perf-test`, `./tabrail-reader-test`, `./tabrail-slot-test` (one at a time) -- expected: every line `ok`
