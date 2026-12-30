---
title: 'The needs-you mark on folded groups and scroll markers'
type: 'feature'
created: '2026-12-29'
status: 'in-review'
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
- Tests: `draw/tests/attention.rs`, `attention/{scroll,range,groups,cost}.rs`, `draw/view/tests/marker.rs`, `head/tests/mark.rs`, `ghost/tests/attention.rs`, `test/tabrail-attention-test`.
- Perf is the spec chat's (plain, 75 tabs, 10 waiting chats and 3 folded groups).

## Implementation Notes

- The spec chat accepted seven readings before any code: (1) the mark stands after the count and before the `▷ +` end ("before the timer" is read as the ▷, the timer's start button: a running timer's label stands right after the name, before the count); (2) the name gives way to the mark, drawn only where the name keeps min(its length, 8) characters (the rule of `⇡2` in `row.rs`), the count goes before the mark; (3) a scroll marker's mark stands in the column of the headers' `+`, its text and N unchanged, over a range that includes the row the marker covers; (4) a hidden tab is `!current` with `class::of == NeedsYou`; (5) `screen` keeps its signature, `screen_with` takes the settings read as a closure; (6) the ghost of a dragged group stays unmarked, a tab dragged across a marked header lights it; (7) `lit` and the marker's line moved to files of their own for the line count.
- The spec chat's additions: the closure is pinned with a counting closure (0 calls where nothing is folded and nothing scrolled, 1 at most otherwise), and a chat in a group folded and scrolled out of view marks one line, never two. The story file had no closing tag: `</frozen-after-approval>` is added after the matrix (line 47), nothing above line 46 moved (`sed -n 14,45p` hashes to `b97f66d1ba725707` before and after).
- Seams: `head::row` is `head::marked(.., None)` (every pinned test of an unmarked header stands); `view::cut` takes a closure from a range of rows to the mark (its one caller is `screen_with`); `look::shapes_here()` is the closure frame.rs passes. `Marks` (`draw/attention.rs`) is lazy: the pass over the tabs and the settings read wait for the first folded header or marker that asks, and the read for the first hidden chat that needs the user (a header too narrow to draw it has still asked).
- Moves for the line count: `lit` and `lit_in` to `head/lit.rs` (re-exported, the pinned `head::lit_in` path stays), the marker's line to `draw/view/marker.rs`.
- No pinned test was edited: the existing test files gained only `mod` lines.
- Perf (the spec chat's run): `tabrail-perf-test` has no groups and no fold (`CLAUDES=N CLAUDESTATE=waiting` gives waiting chats, in `Default`; `GATEWAIT=1` the refused push), so the story's 3 folded groups need a groups file in `@tabrail_groups`, `@group` on the tabs and `@sidebar_fold`, with the shown tab outside them; and `idle=` is the tmux server's CPU while this cost is in the sidebar process. What was timed, once, by a temporary test that is not in the PR: `screen_with` in a debug build, `|| false` for the settings read (no file I/O), 75 tabs in 10 groups, 3 folded, with and without waiting chats in them: 289 and 281 µs a frame. Both cases make the pass over the tabs, so neither is a baseline from before the story.

## Review Triage Log

| # | Source | Finding | Verdict |
|---|--------|---------|---------|
| 1 | advisor 2 | the perf harness has no groups and no fold | told the spec chat, with the setup; micro-timing in the notes |
| 2 | advisor 3, blind 1 | docs say the file is read only where a mark is drawn (`draw.rs`, `attention.rs`, AGENTS) | fixed: read where a hidden chat needs the user |
| 3 | advisor 4, gap 2, gap 7 | no unit test of a `▼` over a chat below, one-sided ranges, no marker with shapes | fixed: `scroll.rs`, `range.rs` |
| 4 | advisor 4, gap 5 | the marker's width rule and geometry unpinned | fixed: `view/tests/marker.rs`, `scroll.rs` |
| 5 | advisor 4 | the drag across a marked header only in a unit test | fixed: a real drag in `tabrail-attention-test` |
| 6 | advisor 5, 7 | `head/tests.rs` at 100 lines; two shell labels | fixed |
| 7 | gap 1 | a folded group not marked by another group's chat, untested | fixed: `groups.rs` |
| 8 | gap 3 | `Class::Done` never reached by a test | fixed: the `unseen` fixture, `@finished` in the shell test |
| 9 | gap 4 | the mark cell uncached survives | fixed: two folded hot headers and two markers, one read |
| 10 | gap 6 | the threshold's lead and time terms, cut-name spans | fixed: `head/tests/mark.rs` |
| 11 | gap 8 | a dragged marked group's ghost | fixed: `ghost/tests/attention.rs` |
| 12 | gap 9, blind 2 | the lazy pass unpinned, and "the one pass" was two | fixed: one pass, a test-only counter in `cost.rs` and `scroll.rs` |
| 13 | blind 3, 4, 5, gap | a wrong comment, a vacuous assert, labels, "screen as it was" | fixed |
| 14 | edge 1 | two groups of one name: a marker and a header can disagree | left: a hand-written duplicate `Default`, cosmetic |
| 15 | edge 2 | a name `clean()` changes: the mark in the last column | left: tab rows end there too |
| 16 | edge 3 | a stale `@gate_wait` marks too | left: inherited, the tab's row shows `⇡2` the same |
| 17 | edge 4 | a tab of a group the file lacks is drawn nowhere, so no mark | left: outside the story, as before |

## Verification record

- `cargo test --offline`: 750 passed in the sidebar's binary and 7 in `tabrail_chat`; the one warning (`settings/tests/file.rs:78`, an unused `map`) is from story 6. `cargo build --release --offline` clean but for the old `legend` import warning.
- Shell tests, one at a time, the groups file's hash `d42e44bd9c47` the same around each, on the final build: `tabrail-attention-test` 20, `scroll` 38, `tree` 18, `chats` 5, `tab-drag` 47, `group-drag` 24, `reader` 34 (all rc 0); on the build before the review fixes (one pass instead of two, docs and tests only otherwise): `nav` 40, `tree-drag` 5, `settings` 30, `claude` 10, `notify` 31, `subgroup` 18. The full suite and the perf ABBA are the spec chat's.
- The I/O matrix, row by row: folded one waits (`attention.rs`, shell), folded working (`attention.rs`, `cost.rs`, shell), unfolded (`attention.rs`, shell), nested (`attention.rs`, `groups.rs`), scrolled (`scroll.rs`, `range.rs`, shell), shown tab (`attention.rs`, `scroll.rs`, shell), shapes (`cost.rs`, `range.rs`, shell), narrow (`cost.rs`, `head/tests/mark.rs`, `view/tests/marker.rs`); and the spec chat's folded and scrolled case (`scroll.rs`).
- Mutants on the real files (committed first, restored by the runner, `git status` clean after): 35 under `cargo test --offline` and one under the shell test, all killed: `!t.current` dropped; any class, or NeedsYou and Done, marking; no `folded` check; the subtree cut at `i + 1` or at the end of the list; any hot group marking a header; the `Row::Group` arm dropped or testing only the fold; the mark cell uncached; the pass or the settings read made eager; shapes ignored; the threshold's `min(10)` as 9 and 11, its `+ 2`, its lead, gap and time terms; `mk` out of the ▷ and + columns, out of the padding, the mark before the count, its colour; the marker ranges `0..at`, `0..at + 2`, `at + w..n`, `at + w - 2..n` and the whole list; the marker's `+ 3` as 2 and 4, its width, its trailing blank, its colour; the header's and the marker's mark switched off; and (shell) frame.rs ignoring `Status marks`.
- Scrub of the added lines of `git diff a190742 HEAD`: no hit. Every touched file is under 100 lines, README, CHANGELOG and AGENTS apart.
