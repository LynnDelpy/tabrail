---
title: 'Drag a group with a ghost, level by column'
type: 'feature'
created: '2026-12-03'
status: 'done'
baseline_commit: 'bc930d441a115e4b1762e1133da9227670fcc438'
route: 'dispatch'
review_loop_iteration: 1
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
- `bash -n tabrail-groups tabrail-groups-move && wc -l src/*.rs src/*/*.rs tabrail-*` -- expected: syntax ok, every
  file under 100 (`src/chat/view.rs` is exactly 100 at the baseline and untouched here)
- `./tabrail-group-drag-test`, then `./tabrail-tree-drag-test` (one at a time) -- expected: every line `ok`

## Review Triage Log

Three layers (blind defect hunt, edge cases, verification gaps), plus my own verification run; one patch
pass, no loopback. Each patch's test fails on the code as it stood before it (checked by reverting the
fix with the test in place: six of six).

| # | Source | Finding | Verdict | Route | Evidence |
|---|--------|---------|---------|-------|----------|
| 1 | blind, edge-case | A group ghost's screen is `n-1` lines short, so the clock jumps up and the pane's bottom rows go blank for the whole drag (17 rows for the user's Kunden) | high | patch | `draw.rs:91` pads to `height-1` then pushes the clock; `place` drains `n`, `screen` inserts 1. Measured: 46 → 30 rows. New shell check 46 → 46; the tab ghost is length-neutral, so this is new in this story. |
| 2 | blind, edge-case | A drag let go at its own place rewrites the groups file when a sibling of the dragged group is hidden (no tab, no timer): invisible reorder, and the matrix's Home row says the writer must not run | medium | patch | `home()` took `before` from the file, `level::spot` from the drawn row below. Now the spot is compared with the group's own place *as drawn*; `its_own_place_is_the_one_the_list_draws_not_the_one_the_file_holds`. |
| 3 | blind | One pointer row (the first past the list's last row) drew the ghost below Default while the release landed the group above Default | medium | patch | `levels` returned top level for any blank row above, the trailing one included. Now a blank with no row below offers nothing, so the ghost keeps its place: `past_the_list_s_last_row_offers_no_level_so_the_ghost_keeps_its_place`. CAP-3 "never shows after Default", CAP-4. |
| 4 | blind, edge-case | `row_of` fell back to Default's header for a spot that names a `before`, so the stale-spot filter was vacuous: a `before` that stopped being drawn mid-drag left the ghost somewhere the release would not write | medium | patch | A named `before` now resolves only while it is drawn, as the tab ghost's `under` does; `a_kept_spot_whose_group_is_drawn_no_more_falls_back_to_its_own_place`. |
| 5 | blind, edge-case | A group whose name `clean()` changes showed a full ghost whose release silently did nothing (Default, the other undraggable group, correctly shows none) | low | patch | `drop()` refused the name, `place()` only checked Default. CAP-4 makes the ghost a promise. |
| 6 | verification-gap | The column→level rule was unpinned: `(x / 2)` for `(x - 1) / 2` left every unit and shell test green while moving the matrix's 0-based boundary from column 4 to 3 | medium | patch | Columns used anywhere were 1, 3, 5, 6, 9, 20 only. The new loop walks 1..4 and 5, 6, 20 on Biel's row. |
| 7 | verification-gap | The lower clamp was unpinned: `.min(deep)` for `.clamp(shallow, deep)` stayed green, yet tree-layout.md's "column 2 or 3, or left of it" at column 0 would have sent Biel out to top level | medium | patch | Same loop: columns 0 and 1 (SGR 1 and 2) must still pick Kunden's level. |
| 8 | verification-gap | The matrix's After row never produced its stated output: in both fixtures Biel already sits right after Winterthur, so the row was only ever tested as a no-op | low | patch | `after_the_group_above_at_its_parent_s_level_moves_the_group_too` drags EDK there instead, a real move. |
| 9 | verification-gap | A group ghost's reverse video was asserted nowhere; dropping the `reverse()` call shipped a plain row with every test green | low | patch | Every group assertion went through `text()`, which strips escapes. Now asserted on the built screen. |
| 10 | verification-gap | "Never into itself or a descendant" lost both of its guards with `groups::nests`: it lived only in the awk, tested without a drag | low | patch | `drag::group::drop` gained `inside()`, the guard `nests` used to hold. |
| 11 | verification-gap | "Into a folded group: its last subgroup" was only tested against a folded group with no subgroups, so `place SRC PARENT ''` after a real subtree was unexercised | low | patch | New writer check: Notes last in egov, after FMH, the comment line after it left alone. |
| 12 | verification-gap | `head::ghost`'s timed branch (`" + "`, no `▷`) was never asserted | low | patch | `a_ghost_header_blanks_the_plus_and_the_start_and_keeps_their_columns` covers both branches and pins the column count. |
| 13 | mine (verification run) | `tabrail-groups`' own header documents `tree`, `folder`, `rename-group`, `new-group`, `move-group` and `nest`, but not `place`; only the usage line mentions it | low | patch | The Code Map asks for "documents them in its header". |
| 14 | verification-gap | `park()` moves the ghost and waits a flat 0.55 s, and five scenarios read a row number off the parked screen right after: the suite's tightest timing | low | patch | `park()` now polls until the screen differs from the one captured at the press, as `reset()` polls for its redraw (story 2's flake). |
| 15 | edge-case, blind | A hand-written `Default` line in the groups file lets `place SRC '' ''` land the tree after Default, and makes a group below that line a legal `BEFORE` | low | defer | `nest SRC ''` has the identical hole (`tabrail-groups-move:40`), so the class predates this story; the awk would need the group names per line. The user's file has no Default line. |
| 16 | verification-gap | AC3's counters have two blind spots: `list-panes -s` and `list-clients` are outside both filters, and nothing observes process spawns ("no process or tmux command") | low | defer | The counters do catch every command `drag::left` can emit and every `Source::ask`; story 2's tab suite counts total lines to tmux, and `turn.rs`'s motion fast path is unit-tested. Strengthening it means a per-pid child count. |
| 17 | edge-case | A ghost nested right after a group's own tabs draws its `│` on a row whose tab lines carry none, because the parent's tab rows are not redrawn | low | defer | tree-layout.md's Ghost blocks do not draw that case, so CAP-2's character-for-character test is unaffected. A fix means rebuilding the parent's tab rows mid-drag. |
| 18 | implementer's note | A top-level group dragged away takes the blank row after its tree with it, so the rows below sit one row higher while the button is held, and the ghost gets no blank of its own at top level | low | defer | Length is constant again after #1. Cosmetic; the matrix and the Ghost blocks are silent on a top-level ghost. |
| 19 | verification-gap | `y` returning empty is silent: a pattern that stops matching drags the wrong row instead of failing | low | defer | Pre-existing in every suite's harness (`tabrail-test-lib`), not introduced here. |
| 20 | edge-case | Two group lines with the same name: the first wins in `groups::find` and in the awk, so a drop "before the second X" moves the tree before the first | low | reject | tabrail is name-keyed throughout (folds, timers, a tab's `@group`, every menu), so a duplicate name is already ambiguous for every feature. Keying by line number is a spec change. |
| 21 | edge-case (claim) | Grabbing a subgroup by its name (column ≥ 4 for depth 1) and letting go on its own row again nests it into the group above, which the claim read as CAP-5's "let go where it started" | false | -- | The matrix's first two rows specify exactly that cell: Biel on the row under Winterthur is Biel's own row, column ≥ 4 nests into Winterthur, columns 0–3 are its own place. tree-layout.md's Ghost blocks draw both, and the ghost shows which one will happen. CAP-5's gesture lands on the arrow column. Noted in the ledger as a sharp edge for the user, not changed. |
| 22 | mine (verification run) | The awk's `at = c - 1` can point inside the moved tree (SRC already right before BEFORE) | false | -- | Probed standalone on 8 inputs: the tree is re-emitted at that same point, so the file comes out byte-identical (or only re-indented), and the `cmp` of stripped sorted lines still gates the write. |
