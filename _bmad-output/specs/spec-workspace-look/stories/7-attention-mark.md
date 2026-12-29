---
title: 'The needs-you mark on folded groups and scroll markers'
type: 'feature'
created: '2026-12-29'
status: 'in-progress'
baseline_commit: '631925b'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-workspace-look/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** with the block gone (story 6) the only way a chat that needs Lynn stays unseen is a hidden row: its tab in a folded group, or out of the scroll window (`▲ N more`, `▼ N more`). The block was the one place that never hid it (SPEC CAP-6).

**Approach:** the state goes on the line that hides the tab, the way `⇡2` goes on the tab itself. A folded group's header, and the `▲`/`▼ N more` marker whose range holds the tab's row, show the needs-you mark of story 1 (its colour, the glyph `Status marks` says) when a hidden tab's chat needs her. Nothing else is added.

## Boundaries & Constraints

**Always:**
- Needs you only, by `class::of` (waiting, or a refused push or merge): no mark for working, done, idle or failed. Never for the shown tab (its chat is in front of her, as the notifications skip it).
- A folded group counts the tabs of its own and of the subgroups it hides. The mark stands at the header's right end, after `N tabs` and before the timer, where the name already gives way first; a header too narrow for it draws as before.
- A scroll marker counts the tab rows out of view, and a folded header out of view counts with what it hides.
- No new setting, no tmux call, no new field: everything is in the frame's tabs; where nothing is folded and nothing scrolled it costs nothing, and the idle cost at 75 tabs does not move (ABBA, plain, with 10 waiting chats and 3 folded groups).
- With no hidden chat that needs her every line is byte for byte what story 6 leaves (the pinned tests, unedited). Clicks, drags, the fold click and the scroll view agree with the lines drawn (the mark is part of the line, never a new `Row`).
- Files under 100 lines; README, AGENTS.md and CHANGELOG with a `Check:` bullet (fold a group, mark a chat in it by hand `tmux set -w -t :2 @claude waiting`, the header shows the mark).

**Never:** a mark for another class, a second list, a count, a heading, a setting, a change to `tabrail-nav`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Folded, one waits | folded group, one tab waiting, not shown | header ends with the red mark | N/A |
| Folded, working | same, chat working | header as before | N/A |
| Unfolded | same group open | header as before (the row shows it) | N/A |
| Nested | folded parent, waiting tab in its subgroup | parent's header marked | N/A |
| Scrolled | waiting tab's row below the window | `▼ N more` ends with the mark | N/A |
| Shown tab | waiting chat in the shown tab, hidden by a fold | no mark | N/A |
| Shapes | `Status marks` set to `shapes` | the glyph of the class, same colour | N/A |
| Narrow | header too narrow | drawn as before | N/A |

</frozen-after-approval>

## Code Map

- `src/draw/attention.rs` (new): `Marks`, the lazy set of hidden tabs that need the user (`!current`, `class::of == NeedsYou`) and the mark; `header(i)` for a folded group, `rows(&[Row])` for a scroll marker's range.
- `src/head.rs`: `marked(.., mark)` (the mark's two columns after the count, the name giving way, 8 characters kept), `row` is `marked(.., None)`; `src/head/lit.rs`: `lit` and `lit_in` moved out for the line count.
- `src/draw.rs`: `screen` keeps its signature, `screen_with(.., shapes)` is the new body; `src/draw/view.rs`, `view/marker.rs`: `cut` takes the range-to-mark closure, the marker's line moved to `marker.rs`.
- `src/look.rs`: `shapes_here()`; `src/frame.rs`: passes it.
- Tests: `draw/tests/attention.rs`, `attention/{scroll,cost}.rs`, `head/tests/mark.rs`, `ghost/tests/attention.rs`, `test/tabrail-attention-test`.
- Perf is the spec chat's (plain, 75 tabs, 10 waiting chats and 3 folded groups).
