---
title: 'Drag a group with a ghost, level by column'
type: 'feature'
created: '2026-12-03'
status: 'in-progress'
baseline_commit: 'bc930d441a115e4b1762e1133da9227670fcc438'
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

**Problem:** A group's drop is decided on release by a hidden name-column split and a sibling-ancestor rule, so groups land next to some ancestor of the row let go on, and no drag takes a group out of its parent.

**Approach:** Story 2's ghost for groups: the dragged group folds to its header and that ghost sits at the pointer's row; the pointer's column picks among the levels valid there (tree-layout.md "Which levels a row offers"), the receiving group's header lit (none at top level). The release moves the group's tree to exactly that parent and position in the groups file.

## Boundaries & Constraints

**Always:** Valid levels between the row above (A) and below (B), in the list without the dragged tree: deepest one deeper than A's group, if a group there would show where the ghost is (after that group's own tabs); shallowest B's level, top level when B is blank or the end. Column: the deepest valid level whose arrow column (2 × level, 0-based) is at or left of the pointer, else the shallowest. No valid level: the ghost stays where it last stood. The top blank row puts the group first at top level. Into a folded group: its last subgroup, it stays folded. Never into or after Default; Default never moves (a drag on its header does nothing). Groups-file writes keep spec-nested-groups' rules (subtree, only moved lines re-indented 2 per level, every other line byte for byte, symlink, mode, rename into place). Motion runs no process or tmux command. Press and release on a header without motion off it still folds; time, `▷`, `+` clicks unchanged.

**Never:** Changing Move into group… (keeps `tabrail-groups nest`), tab drags (story 2), tints or icons, keyboard dragging.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Into folded | Biel to the row under Winterthur, pointer column ≥ 4 | Winterthur lit; file: `    Biel` right after Winterthur's line | N/A |
| After | same row, pointer column 0–3 | file: `  Biel` right after Winterthur | N/A |
| Out to top | Biel under St.Gallen (end of Kunden), column 0–1 | Biel top-level right after Kunden's tree | N/A |
| Out one level | New (in Köniz) under Bern's tab, column 2–3 | New becomes Kunden's subgroup after Köniz | N/A |
| First | any group to the top blank row | first line of the groups file at top level | N/A |
| Before Default | 4tw to the row above Default's header, column 0 | after the last top-level tree, before Default | N/A |
| Tree | Köniz (with New, Bern) dragged after Zug | Köniz, New, Bern move together, re-indented | N/A |
| No spot | pointer on Default's tabs | ghost stays; release there | N/A |
| Home | released at its start | file byte for byte unchanged | writer not run |
| Out | released in the neighbouring pane | unchanged, no ghost | N/A |
| Comments | a `#` line inside the moved tree | moves with it, as move-group does | N/A |

</frozen-after-approval>

## Code Map

- `src/drag/group.rs` `drop_on()` -- today's nest/move-group decision from row and column; replaced by the ghost's spot (parent or top level, sibling to go before or last).
- `src/groups.rs` -- `subtree`, `find`, `parent`; `sibling` and `nests` serve only drag/group.rs today: remove them if unused after this story.
- `src/ghost.rs` (story 2) -- the ghost layout for tabs; groups add the folded-header ghost, levels and the lit header.
- `tabrail-groups-move` (55 lines, awk) -- `move-group` and `nest` compute an insertion line `at`, depth `d`, parent `p` and clamp the indent; a new verb, e.g. `place SRC PARENT|'' BEFORE|''`, sets those from the spot. `tabrail-groups` dispatches verbs (line 67) and documents them in its header.
- `tabrail-tree-drag-test` (99 lines) -- drag cases written for the old rules (nest right of the name, sibling-ancestor) and writer checks; the drag cases go, the writer checks stay.
- `README.md` mouse bullet -- the group drag text (name-column split, siblings, "a drag never takes a group out of its parent") is replaced.

## Tasks & Acceptance

**Execution:**
- [x] `src/ghost.rs` -- groups: folded-header ghost with the receiving guides, valid levels from A and B, column pick, lit header (in `ghost/group.rs` and `ghost/level.rs`, with the tab half moved to `ghost/tab.rs`: the 100-line budget) -- CAP-2, CAP-3
- [x] `src/drag.rs`, `src/drag/group.rs` -- release runs the writer with the spot; same spot as the start: nothing -- CAP-4, CAP-5
- [x] `tabrail-groups-move`, `tabrail-groups` -- the place verb: SRC's tree into PARENT (or top level) before BEFORE (or last, never after Default) -- CAP-4
- [x] `src/groups.rs` -- drop helpers left unused
- [x] `src/ghost/tests/tree.rs` -- the matrix's levels and spots on built screens
- [x] `tabrail-group-drag-test` (new, with `-tree` sourced by it) -- the matrix through SGR press, motion and release, file `diff` per move, link and mode kept; `tabrail-tree-drag-test` keeps its writer checks
- [x] `README.md` -- group drag text

**Acceptance Criteria:**
- Given a groups file that is a symlink with mode 640, when any drop lands, then it is still a link and the target keeps mode 640.
- Given a drop, when every sidebar of both test sessions redraws, then all show the group where the ghost was.
- Given 50 motion events in one group drag, then tmux receives no command between the press and the release.

## Verification

**Commands:**
- `cargo build --release --offline && cargo test --offline` -- expected: no new warnings, tests pass
- `bash -n tabrail-groups tabrail-groups-move && wc -l src/*.rs src/*/*.rs tabrail-*` -- expected: syntax ok, every file under 100
- `./tabrail-group-drag-test`, then `./tabrail-tree-drag-test` (one at a time) -- expected: every line `ok`
