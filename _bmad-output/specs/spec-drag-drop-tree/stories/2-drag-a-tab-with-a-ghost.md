---
title: 'Drag a tab with a ghost'
type: 'feature'
created: '2026-12-03'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-drag-drop-tree/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-drag-drop-tree/tree-layout.md'
  - '{project-root}/_bmad-output/specs/spec-drag-drop-tree/brownfield.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The sidebar sees only press and release, so nothing shows while a tab is dragged, and the release decides before/after by drag direction: tabs land next to, not where, the user aimed.

**Approach:** Track left-button motion. From the first motion off the pressed row, the tab's row leaves its place and its ghost (the tab's row in reverse video, with the receiving group's guides) sits at the pointer's row, the list opened around it, the receiving group's header lit. The release puts the tab exactly there; a release where it started, or a drag that ends outside the sidebar, changes nothing and leaves no ghost.

## Boundaries & Constraints

**Always:** The ghost's spot comes from the row above it in the list without the tab: a tab of G → right after that tab in G; G's unfolded header → G's first tab; G's folded header → last in G, G stays folded, its count grows. A row whose above-row is blank or the top leaves the ghost where it last stood. Lit header: its tint band at the guides' brightness (story 1). Every row shown at the press stays shown during the drag. Motion events redraw with `draw::changes` only and run no process and no tmux command; tmux is asked on the press and the release only. A press and release on the same row with no motion off it is a click (go to the tab). Nothing switches tabs before the release (AGENTS.md).

**Never:** Ghosts for group drags (story 3; group drags keep today's release rules), keyboard cancel, autoscroll, a ghost in the other sidebars, dragging into another session.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Into after | Zug's tab dragged to the row under Köniz's `~` tab | ghost there with Köniz's guides, Köniz's header lit; release: `@group` Köniz, window right after Köniz's tab | N/A |
| First | dragged to the row under unfolded EDK's header | release: EDK's first tab (window before EDK's first) | N/A |
| Folded | dragged to the row under folded Biel | release: `@group` Biel, Biel still folded, `2 tabs` | N/A |
| Empty group | group with no own tabs, only subgroups (Kunden), row under its header | release: `@group` Kunden, no move-window | N/A |
| No spot | pointer on a top-level header with a blank row above it | ghost stays at its last spot; release there | N/A |
| Back home | dragged two rows down and back to its own row, released | nothing runs, screen as before the press | N/A |
| Out | dragged into the neighbouring pane, released there | nothing runs, the sidebar shows no ghost | N/A |
| Click | press and release on a tab row without motion | goes to that tab, as today | N/A |
| Default | dragged under Default's header | joins Default | N/A |

</frozen-after-approval>

## Code Map

- `src/main.rs:46` -- `\x1b[?1000h` (press/release): becomes button-event tracking `?1002h`; mode off on exit if it is switched off today. 99 lines; every wake runs `display -p` and `list-panes` before drawing, then handles clicks: motion needs a path that redraws from the last frame's tabs, groups and screen. Split the loop body out to stay under 100.
- `src/input.rs:25` -- keeps buttons 0 and 2 only; left motion arrives as button 32 with `M`.
- `src/drag.rs:21` `left()` -- `drag: Option<(row, col, Row)>` from the press; release → `drop_on` (tab: `set -w @group`, `move-window -a/-b`, `move-window -r`, refresh). The new spot replaces the direction rule for tabs.
- `src/draw.rs` `Screen { lines, rows }` and `src/row.rs` `tab()` -- the ghost row is `row::tab` with the receiving group's guide prefix (story 1), reverse video.
- `tabrail.tmux:12-17` -- `MouseDown1Pane` sends to a sidebar without selecting it; `MouseDrag1Pane` → `send-keys -M` when `mouse_any_flag`; `MouseDragEnd1Pane` → `send-keys -M -t =`. `~/Dev/vmConfig/tmux-mouse.conf` rebinds `MouseDragEnd1Pane` after it (live config: a change there is its own lde/ branch and PR in vmConfig).
- `brownfield.md` "Mouse" -- tmux reports the drag end to the pane under the pointer.

## Tasks & Acceptance

**Execution:**
- [ ] `src/input.rs` -- left motion (32) becomes a drag event with column and row -- CAP-2
- [ ] `src/main.rs` + a new file for the loop step -- `?1002h`; motion redraws without tmux calls -- constraint
- [ ] `src/ghost.rs` (new) -- from the press frame and the pointer row: lines and rows with the tab's row removed, the ghost inserted, the header lit; the spot (group, before/after which tab, or none) -- CAP-2, CAP-4
- [ ] `src/drag.rs` -- release applies the spot; same spot as the start or no motion off the row: nothing or the click -- CAP-4, CAP-5
- [ ] leaving the sidebar -- first confirm on a throwaway server how tmux 3.8 reports motion and release once the pointer leaves the pane, then make that drag end with no ghost and no change -- CAP-5
- [ ] `src/ghost/tests.rs` -- the matrix rows on built screens
- [ ] `tabrail-tab-drag-test` (new) -- the matrix through SGR press, motion `\e[<32;C;RM` and release, on a throwaway server
- [ ] `README.md` -- mouse bullet for tabs: ghost, where it lands, cancel

**Acceptance Criteria:**
- Given a drag in progress, when a tmux change (a tab's title) triggers a redraw, then the ghost stays at the pointer's row.
- Given a completed drop, when every sidebar redraws, then all of them show the tab at its new place.
- Given 50 motion events in one drag, then tmux receives no command between the press and the release.

## Design Notes

If tmux sends nothing to the sidebar once the pointer leaves it, one way: the sidebar sets a global option on the press (e.g. `@sidebar_drag` with its pane) and clears it on its release; `MouseDrag1Pane`/`MouseDragEnd1Pane` over a non-sidebar pane with the option set clear it and send `sidebar-refresh`, and the sidebar drops its ghost when the option is gone. A new option name goes into AGENTS.md's list.

## Verification

**Commands:**
- `cargo build --release --offline && cargo test --offline` -- expected: no new warnings, tests pass
- `wc -l src/*.rs src/*/*.rs` -- expected: every file under 100
- `./tabrail-tab-drag-test`, then `./tabrail-tree-drag-test` (one at a time) -- expected: every line `ok`
