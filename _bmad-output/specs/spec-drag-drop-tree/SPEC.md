---
id: SPEC-drag-drop-tree
companions:
  - tree-layout.md
  - brownfield.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Groups as a tree, drag and drop with a ghost

## Why

Pain for the sidebar's user, after spec-nested-groups shipped: a subgroup is not noticeable as one (one column of indent, its own full-width tint, so Kunden's EDK … St.Gallen read as top-level groups), and dragging feels off: rules decided on release (a hidden name-column split, a group landing next to some ancestor of the row it was let go on, direction-dependent before/after) put tabs and groups somewhere other than where the user aimed, with nothing on screen while the button is held. Drag and drop should show where the thing will land, and land it there.

## Capabilities

- **CAP-1**
  - **intent:** Every sidebar shows subgroups as a tree: guides connect each subgroup to its parent, two columns per level, in the parent's hue.
  - **success:** On the tree in tree-layout.md, `capture-pane` of every sidebar matches its Guides block character for character; each guide character's colour is its parent's tint hue, brighter than the tint band; a flat groups file draws as before this spec.
- **CAP-2**
  - **intent:** While the left button is held on a tab or a group, the sidebar shows a ghost of it at the pointer's row, the rest of the list opened around it, indented to where it would land, the receiving group's header lit.
  - **success:** SGR press on Biel's header and drag events to the row under Winterthur: the screen matches tree-layout.md's Ghost blocks for those pointer columns, Biel's own row gone; each further drag event moves the ghost to the pointer's row within one redraw; nothing in tmux or the groups file has changed yet.
- **CAP-3**
  - **intent:** Moving the pointer left or right during a drag moves the ghost among the levels valid at that row: into the group above, after it, or out to any ancestor's level up to top level.
  - **success:** On the last row of Kunden's tree, pointer columns from right to left step Biel's ghost from inside St.Gallen to Kunden's level to top level; a row with one valid level ignores the column; a dragged group never shows inside itself or after Default.
- **CAP-4**
  - **intent:** Letting go applies exactly what the ghost showed: a group moves with its tree to that parent and position in the groups file, a tab gets that group and that place among its tabs; every sidebar shows the result.
  - **success:** For each ghost position reached in CAP-2 and CAP-3, the release leaves the groups file (or the tab's `@group` and window order) so that every sidebar draws the item where the ghost was; groups-file `diff` shows only the moved lines.
- **CAP-5**
  - **intent:** A drag let go where it started, or ending outside the sidebar, changes nothing and leaves no ghost.
  - **success:** Press on Biel, drag down two rows and back, release: groups file and tmux unchanged, screen as before the press. Press on Biel, drag into the neighbouring pane and release there: same, and the sidebar shows no ghost.

## Constraints

- Supersedes spec-nested-groups' drag rules (the name-column split, the sibling-ancestor rule, before/after by drag direction) and its non-goals "a drag preview or drop marker" and "taking a group out of its parent by drag"; README.md's mouse text changes with it.
- The ghost takes only spots where the item shows after the drop (tree-layout.md, "Which levels a row offers"): tabs among a group's own tabs, above its subgroups; groups after a group's own tabs. Default stays top-level and last, holds no subgroups and never moves.
- A dragged group shows as its folded header and moves with its whole tree; never into itself or a descendant.
- Clicks stay: press and release on the same row without the ghost leaving it fold a group or go to a tab; time, `▷` and `+` clicks as today.
- Groups-file writes keep spec-nested-groups' rules: whole subtree, only moved lines re-indented (2 spaces per level), comments and every other line byte for byte, through a symlink, mode kept, renamed into place, never broken or empty.
- During a drag the sidebar draws only changed lines (`draw::changes`) and runs no process and no tmux command per motion event.
- Standard library only, files under 100 lines (AGENTS.md); main.rs, draw.rs, control.rs are at 95–99 (brownfield.md).

## Non-goals

- Keyboard dragging or cancelling.
- Scrolling the list while dragging past its end.
- Dragging several tabs at once, or across sessions.
- Changing tints or icons; a subgroup still keeps its own tint band.
- Drop previews in the other sidebars.

## Success signal

On a throwaway tmux server with a copy of the user's groups file (Kunden > EDK … St.Gallen, Köniz > New, Bern), each group holding a tab: every sidebar draws tree-layout.md's Guides block; SGR drags of Biel walk through the Ghost blocks, and each release leaves the groups file differing from the original only in Biel's line, with every sidebar showing Biel where the ghost was; a tab of Zug dragged to the row under Köniz's header becomes Köniz's first tab; a drag released in the neighbouring pane changes nothing.

## Assumptions

- The ghost is the dragged row in reverse video; the dragged row's own place closes up during the drag.
- While dragging, every group shown at the press keeps showing, even if the dragged item was what kept it visible.
- The pointer column picks the deepest valid level whose arrow column is at or left of the pointer, else the shallowest valid one.
- Into a folded group: the item goes last in it, the group stays folded, its count grows.
- A row with no valid spot for the dragged item leaves the ghost where it last stood; the top blank row puts a group first at top level.
- Only the sidebar the drag started in shows the ghost; the others redraw after the drop.
