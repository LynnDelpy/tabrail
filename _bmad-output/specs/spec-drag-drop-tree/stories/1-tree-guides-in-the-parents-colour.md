---
title: 'Tree guides in the parent''s colour'
type: 'feature'
created: '2026-12-03'
status: 'done'
baseline_commit: '76f52bc007dcc47e24d6afe6a1fb3f67a8435870'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-drag-drop-tree/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-drag-drop-tree/tree-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A subgroup sits one column in under its parent with its own full-width tint, so Kunden's EDK … St.Gallen read as top-level groups.

**Approach:** Two columns per level with box-drawing guides (`├ └ │`) that connect each subgroup to its parent, each guide in its parent's tint brightened, exactly as tree-layout.md's Guides block. The guide columns are on the sidebar background; a subgroup's tint band starts at its fold arrow.

## Boundaries & Constraints

**Always:** Guides follow only *shown* groups (a group shows while it or a descendant holds a tab or has a timer; a folded ancestor hides its tree): `└` on a parent's last shown subgroup, `│` in an ancestor's column only while that ancestor has a shown subgroup further down. A group's own tab rows carry `│` under its arrow only when shown subgroups follow them. A tab's `❯` stays one column right of its group's arrow. Time, `▷`, `+` and every click on them work at their new columns. A flat groups file draws byte for byte as before.

**Never:** Changing tints, icons, the blank line after each top-level tree, the Move to group… picker's indent, or drag rules beyond keeping the nest column on a header's name.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Tree | tree-layout.md's file, Köniz and Bern unfolded | screen equals its Guides block (text) | N/A |
| Last shown | St.Gallen last line but holds no tab, FMH before it does | FMH gets `└`, column 0 blank below it | N/A |
| Folded parent | Köniz folded | `├ ▸ Köniz  3 tabs`, no New/Bern rows, no `│` under Köniz's arrow | N/A |
| Flat | groups file without indentation | lines identical to before this story | N/A |
| Colour | guide in column 0 of Kunden's tree | foreground has Kunden's hue (#4f4821), clearly brighter than its band | N/A |
| Narrow | depth 2 at width 26 | name cut before time, `▷`, `+`; guides never cut | N/A |

</frozen-after-approval>

## Code Map

- `src/draw.rs:60` `screen()` -- walks groups, skips hidden trees, pushes `head::row` and `row::tab` lines; 95 lines, so the guide computation (which groups show, last-shown flags per level, prefix per row) goes to a new file, e.g. `src/tree.rs`.
- `src/head.rs:20` `row()` -- builds `"{indent}▾ {name}"` from `" ".repeat(depth)` with the tint (`rgb(48, …)`) from column 0; the time span and `+` column are counted from the drawn text, so a prefix passed in moves them correctly.
- `src/row.rs:7` `tab(tab, indent, …)` -- `indent` spaces then ` ❯ name`; `least` uses `indent` to decide whether the program fits.
- `src/draw.rs:19,27` `fg`, `rgb(layer, hex)` -- colour helpers; a brightened tint needs a foreground (`rgb(38, …)`) from a lightened hex.
- `src/drag/group.rs:23` -- nest when `col >= g.depth + 3` (1-based name column); becomes `2 * depth + 3` with guides.
- `src/head/tests.rs`, `src/row/tests.rs`, `src/drag/tests/tree.rs` -- unit tests that build rows or click by column.
- `tabrail-tree-test`, `tabrail-tree-drag-test`, `tabrail-subgroup-test`, `tabrail-timer-click-test` -- capture-pane expectations and SGR click columns for nested trees.
- `README.md` example block and "Groups in groups" bullet -- "one column further right" becomes guides, two columns per level.

## Tasks & Acceptance

**Execution:**
- [x] `src/tree.rs` (new) -- per drawn row the guide prefix (text and colours) from the group list, tabs, timers and folds -- keeps draw.rs under 100
- [x] `src/draw.rs`, `src/head.rs`, `src/row.rs` -- take the prefix instead of a space indent; tint band starts after it -- CAP-1
- [x] `src/drag/group.rs` -- nest column `2 * depth + 3` -- nesting still on the name until story 3
- [x] `src/head/tests.rs`, `src/row/tests.rs`, new `src/tree/tests.rs` -- the matrix rows as unit tests (text without colour codes, plus the colour row)
- [x] `tabrail-tree-test` and the other tests above -- expected screens and click columns for 2 columns per level
- [x] `README.md`, `groups.conf.example` -- guides, two columns per level

**Acceptance Criteria:**
- Given two sessions on one test server, when the groups file gains an indented line, then both sessions' sidebars draw the guides on their next redraw.
- Given a click on a nested header's time or `+`, when released on the same column, then the timer toggles or the name field opens as before.

## Verification

**Commands:**
- `cargo build --release --offline && cargo test --offline` -- expected: builds without new warnings, tests pass
- `wc -l src/*.rs src/*/*.rs` -- expected: every file under 100
- `./tabrail-tree-test && ./tabrail-tree-drag-test && ./tabrail-subgroup-test && ./tabrail-timer-click-test` (one at a time) -- expected: every line `ok`

**Manual checks (if no CLI):**
- On a `tmux -L` copy of `~/Dev/vmConfig/tabrail-groups.conf`, `capture-pane -e` shows the guides in each parent's hue, the subgroup bands starting at their arrows.

## Review Triage Log

| # | Source | Finding | Verdict | Route | Evidence |
|---|--------|---------|---------|-------|----------|
| 1 | verification-gap | Guide colour beyond column 0 (New's `├`, Bern's `└`, an ancestor `│` at column 2) never asserted | low | patch | Pre-verified: look.rs checks column 0 and Köniz's own tab-row `│` only; `path[depth - 1]` / `w[0]` swapped for `path[0]` would pass. |
| 2 | edge-case, blind, verification-gap (other) | Lead never cut: deep header or tab rows wider than a narrow pane wrap, arrow and name can vanish | low | reject | Real (head.rs `room` subtracts `ind` without cutting it), but at the default width 26 a header overflows only from depth 9; the fix needs guards and the frozen intent says guides are never cut. |
| 3 | edge-case | `colour()` sends a tint at exactly 200 halfway to white, its doc says scale | low | patch | `max < 200` in tree.rs; code is the better behaviour (scaling leaves guide = band), doc corrected. |
| 4 | edge-case | Task paths `src/tree.rs`, `src/tree/tests.rs` do not exist | low | reject | Fix edits this build's spec; the module is `src/draw/tree.rs` to keep main.rs at 99, README Files table names it. |
| 5 | blind | Guides block compared by stem only; CAP-1 "character for character" untested | low | reject | tree-layout.md's right edge is self-inconsistent (Winterthur `+` at 31, others 32, tab rows 29) and says `▷ +` as today; fix edits the spec. |
| 6 | blind | Colours never checked on a live `capture-pane -e` | false | reject | draw.rs pushes `head::row` / `row::tab` strings unchanged; look.rs asserts those escapes; manual `-e` check done at implement. |
| 7 | blind | Flat byte-for-byte not pinned with escapes | low | patch | head tests pin start, end and reset count for a flat header; no escaped pin for a flat tab row. |
| 8 | blind | `colour()` barely brightens tints just under 200, `#ffffff` not at all | low | reject | Palette tints top out at 0x73; only bright hand-written bands (unreadable under the text colour) hit it; fix changes the colour rule. |
| 9 | blind | Test helpers (escape stripper, Tab builder, `TOP`) duplicated | low | reject | Refactor, no defect; the stripper already existed in head tests before this story. |
| 10 | blind | README example has no blank line between top-level trees | low | defer | Pre-existing: the example lacked it before this story. |
| 11 | blind | README "Groups in groups" bullet is one long sentence | low | reject | Style only, no named harm; matches the README's dense bullets. |
| 12 | blind | Column arithmetic in four places (`2 * depth + 3` in drag/group.rs) | false | reject | Story prescribes the nest column; `a_header_s_name_starts_at_column_2_depth_plus_3` reads the real layout and keeps them in step; story 3 replaces the rule. |
| 13 | blind | `walk` and `screen` repeat subtree/parent scans; `n` shadowed | false | reject | ~25 groups per redraw, negligible; shadowing is local to the loop body. |
| 14 | blind | `walk` panics if `keep` is shorter than `groups` | false | reject | draw.rs builds `keep` from `groups`; only a hand-written test slice can mismatch, and it fails loudly. |
| 15 | blind | `▷` on a nested header has no live test | false | reject | `▷` uses the same `span` tuple as the time, whose nested click is live-tested; its column is unit-tested in look.rs. |
| 16 | blind | tree/tests.rs module doc names tests that are in look.rs | low | patch | Lines 1-2 list colour and narrow; those are in tests/look.rs. |
