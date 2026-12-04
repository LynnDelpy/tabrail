# Brownfield: drawing and dragging today

## Drawing

- `src/draw.rs` `screen()` walks groups in file order: header (`src/head.rs` `row()`), then the group's
  own tabs (`src/row.rs` `tab(tab, indent, …)`), a folded group skipping its subtree; a group shows
  while it or a descendant holds a tab or has a timer. One blank row after each top-level tree; row 0
  is blank. `Screen.rows` maps each row to `Row::Group(name, time span, + column)`, `Row::Tab(id)` or
  `Row::Nothing`.
- Indent is `depth` columns (head.rs `" ".repeat(depth)`, row.rs `indent`); the header's tint
  (`rgb(48, hex)`, background) runs from column 0 to the row's end. The time, `▷` and `+` columns are
  computed from the drawn text: guides move them.
- `draw::changes` writes only lines that changed (AGENTS.md: a full redraw clobbers an open menu).

## Mouse

- `src/main.rs:46` turns on `?1000h` (press and release) and `?1006h` (SGR): no motion is reported.
  Drag motion needs button-event tracking (`?1002h`); `src/input.rs` keeps buttons 0 and 2 only and
  drops 32 (left drag).
- `tabrail.tmux` already passes drags to a pane that asks for the mouse: `MouseDrag1Pane` →
  `send-keys -M` when `mouse_any_flag`; `MouseDown1Pane` on a `@sidebar` pane sends without selecting
  it.
- tmux reports `MouseDragEnd1Pane` to the pane under the pointer (comment in
  `~/Dev/vmConfig/tmux-mouse.conf`, which rebinds it after tabrail.tmux: `send -M -t =` plus copy-mode
  handling), and `MouseDrag1Pane` motion over another pane goes to that pane. A drag that leaves the
  sidebar never reports its end to it.
- `src/drag.rs` `left()` holds `(row, col, Row)` from the press and acts only on the release; a press
  and release on the same row are clicks (fold, go to tab, timer toggle on its span, `+`).

## Drops today (replaced by this spec)

- Tab on a tab: `@group` set to that tab's group, `move-window -a/-b` (after when dragged down) next
  to it, `move-window -r`. Tab on a header: joins that group after its last tab.
- Group (`src/drag/group.rs`): on a header at or right of column `depth + 3` → `tabrail-groups nest`
  (last subgroup); left of it or on a tab row → `move-group` next to the row's group or its ancestor
  that is the dragged group's sibling, above dragged up, below its tree dragged down; no sibling →
  nothing. No drag changes a group's parent to a shallower one.

## Groups-file writers

- `tabrail-groups` (bash, 71 lines) holds `tree`, `folder`, `rename-group`, `new-group`,
  `move-group SRC ONTO` (above ONTO's line if higher up, else below its tree) and `nest SRC PARENT|''`
  (below PARENT's tree one level deeper, `''` top level); `tabrail-nest` is Move into group…'s picker.
  Both verbs move a line with its subtree and re-indent only moved lines. A drop "at this spot, this
  level" needs a writer that takes the new parent (or top level) and the sibling to go before (or
  last).
- Tests on throwaway servers: `tabrail-tree-test`, `tabrail-tree-drag-test`, `tabrail-subgroup-test`
  (AGENTS.md harness; memory: never run two tabrail tests at once).

## Budgets

- `src/main.rs` 99, `src/draw.rs` 95, `src/control.rs` 97, `src/drag.rs` 80, `src/head.rs` 48 lines;
  100 is the limit: drag state and ghost layout go to their own files.
