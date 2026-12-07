---
title: 'Grow the corner to work the list'
type: 'feature'
created: '2026-12-04'
status: 'in-progress'
route: 'dispatch'
review_loop_iteration: 0
baseline_commit: '3d652e13d1c4689b085a68a8b33757873cd866d8'
context:
  - '{project-root}/_bmad-output/specs/spec-todo-list/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/corner-layout.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/brownfield.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The small corner (story 2) shows the list but Lynn cannot rank, write, finish or delete from it.

**Approach:** A click into the corner grows it to the whole list (corner-layout.md Grown) with the keyboard: select, add, edit, level, done, delete, detail by keys or a right-click menu, every change written through `tabrail-todo` (story 1). A click back into the work pane or Esc shrinks it to its small form.

## Boundaries & Constraints

**Always:** Keys: arrows or j/k select, `a` add, `e` edit, `x` done, `d` delete, `1 2 3` high, normal, low, Enter toggles the detail (origin `me` or `tabrail session <id>`, time, detail line), Esc shrinks. `a`/`e` open a one-line field (Enter keeps, Esc drops). Lynn's adds are normal, origin me, tagged with the current tab's group, with no cap. Right-click menu per item (Edit…, High, Normal, Low, Done, Delete, Show detail) and `+` on the keys row. Only the clicked tab's corner grows; shrinking returns the keyboard to the pane that had it. Selection stays on the same item when the list changes underneath.

**Never:** Drag to reorder (levels order the list), editing tags or origin, undo, changes to the small form's content.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Grow | click the corner | Grown block, keyboard in it | N/A |
| Shrink | click the work pane / Esc | Small block, keyboard back in the work pane | N/A |
| Add | `a`, "renew harbor token", Enter | normal item, tag of the tab's group, in every corner | N/A |
| Level | `1` on a low item | high, moves first, selection follows | N/A |
| Done | `x` | gone from every corner, in todo.done | N/A |
| Delete | `d` | gone, in no file | N/A |
| Detail | Enter on an agent item | origin, time, detail under it; Enter again hides | N/A |
| Menu | right-click an item, Low | low | N/A |
| Duplicate | `a` with an open item's text | field shows the refusal, nothing added | N/A |
| Underneath | an agent adds while grown | appears within 1 s, selection unchanged | N/A |
| Tall | 40 items, grown height 20 | scrolls with the selection | N/A |

</frozen-after-approval>

## Code Map

- story 2's corner program -- gains the grown form, key handling and a field; grows and shrinks its own floating pane (`resize-pane`/position) on focus.
- `tabrail.tmux:12` -- `MouseDown1Pane` selects a non-sidebar pane: the click gives the corner the keyboard; `:20` `MouseUp3Pane` sources menu files only for `@sidebar` panes: the corner needs its own branch.
- `src/menu.rs` -- menu files per row, sourced by the mouse binding (AGENTS.md: menus opened by a command ignore clicks).
- `tabrail-reader-size` -- how the reader bar grows on focus and shrinks when the tab's own pane is selected.
- `tabrail-todo` (story 1) -- every write.

## Tasks & Acceptance

**Execution:**
- [x] corner program -- grown form, keys, field, detail -- CAP-2, CAP-3, CAP-5
      (`tabrail-corner-big` the Grown block and the row menus, `tabrail-corner-keys` the terminal and
      the keys, `tabrail-corner-item` the selection, the field and the writes; `tabrail-todo show ID`
      is the one read added for the origin, time and detail line CAP-5 asks for)
- [x] grow/shrink on focus -- hooks or bindings as the reader bar does -- CAP-2
      (pane option `@corner_big`; `tabrail.tmux`'s `window-pane-changed` pokes C-g into a corner that
      takes the keyboard and Esc into one that loses it, `session-window-changed` into one left behind
      by a tab switch, both `run -C` formats that cost nothing while none is grown. Focus events were
      the first try and need the global `focus-events`, which is not ours to set: AGENTS.md)
- [x] `tabrail.tmux` + menu files -- right-click menu on corner rows -- CAP-3, CAP-6
      (`tabrail-mouse.tmux`: `MouseUp3Pane` sources a menu file for a grown corner as for a sidebar,
      and `MouseDown1Pane` now selects a corner pane. Each menu item sends `C-x ROW . KEY` back to the
      program, so no item's text is quoted into a tmux command. The corner asks for mouse reporting,
      or tmux's own pane menu takes the right press: AGENTS.md)
- [x] `tabrail-corner-test` (or a second test file) -- the matrix through SGR clicks and send-keys
      (`tabrail-corner-test-big`, 16 checks; `tabrail-corner-test`'s click check moved into it)
- [x] `README.md` -- keys, menu, grow/shrink
      (and AGENTS.md: `@corner_big`, and four pitfalls this story paid for)

**Acceptance Criteria:**
- Given a grown corner in tab 1, when Lynn switches to tab 2, then tab 2's corner is small and tab 1's is small on return.
- Given any change from the grown corner, then the list file still parses by `tabrail-todo list` and hand-written lines are byte for byte unchanged.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no new warnings
- `./tabrail-corner-test`, then `./tabrail-reader-test` (one at a time) -- expected: every line `ok`
