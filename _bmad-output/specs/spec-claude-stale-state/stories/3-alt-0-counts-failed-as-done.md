---
title: 'Alt+0 counts a failed Claude as done'
type: 'feature'
created: '2026-12-07'
status: 'done'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-claude-stale-state/SPEC.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** A turn ended by an API error now leaves `@claude` `failed` (story 1); Alt+0 knows only `waiting` and `done`, so it would never visit a Claude that stopped on an error (SPEC CAP-2).

**Approach:** `tabrail-jump` puts `failed` in the done tier, ordered among the done tabs by `@claude_waits` as they are.

## Boundaries & Constraints

**Always:** Tier 0 `waiting`, tier 1 `done` and `failed`, nothing else changes in the helper (one `list-panes`, at most one `select-window`, silent, exit 0).

**Never:** Touch the hook, `src/` or the sidebar's look; a tier of its own for `failed`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Failed among done | A done 1000, B waiting 1200, C done 1100, K failed 1050; on idle `shell` | presses: B, A, K, C, B | N/A |
| Failed in a shell | `@claude` failed left on a plain shell tab | never visited | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-jump:20-23` -- the awk filter `p[8] != "waiting" && p[8] != "done"` and `tier = p[8] == "waiting" ? 0 : 1`; header comment names the tiers.
- `tabrail-jump-test` (92 lines) -- `stand NAME STATE WAITS` adds a stand-in Claude tab; the success-signal tabs A, B, C at line 40; checks compare press sequences (`jump shell 4`).
- `README.md` -- the Alt+0 bullet (waiting before done) and the `tabrail-jump` / `tabrail-jump-test` rows of the Files table.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-jump` -- `failed` passes the filter into tier 1; header comment says so.
- [x] `tabrail-jump-test` -- a failed stand-in K (1050) beside A, B, C and a failed `@claude` on a shell tab; existing sequences updated where K now appears; stays under 100 lines.
- [x] `README.md` -- Alt+0 bullet: a Claude `✗` failed counts as done; Files table rows.

**Acceptance Criteria:**
- Given `./tabrail-jump-test` run alone, then every line reads `ok` and it exits 0.

## Verification

**Commands:**
- `bash -n tabrail-jump tabrail-jump-test && wc -l tabrail-jump tabrail-jump-test && ./tabrail-jump-test` -- expected: parse, under 100 lines, all `ok`, exit 0. Never two tabrail tests at once.

## Implementation Notes

- **The matrix's stand-in is named K, and the test already has a K.** `test/tabrail-jump-test` makes a
  tab called `K` for the `@corner` case, and `main:=K` would match two windows, breaking the four
  checks that use it. The letter is a label, not a requirement -- what the row specifies is that a
  failed Claude sorts in the done tier by `@claude_waits`, between A at 1000 and C at 1100 -- so the
  stand-in is `J` and the sequences read `B A J C B`. Flagged rather than renaming an unrelated tab,
  and rather than treating a label as frozen intent.
- The filter became a regex, `p[8] !~ /^(waiting|done|failed)$/`, instead of a third `&&` comparison:
  it says the same thing in less room and keeps the line inside the file's own width. `tier` is
  unchanged, so `done` and `failed` share the second tier by construction rather than by a new branch.
- The "failed on a plain shell tab" row needed no new tab: `D` already carries `@claude` on a shell
  for the waiting case, so it is toggled to `failed` and back, and both states of that row are tested.
- One sequence went from 4 presses to 5, because with four tabs in the order it takes five to show the
  wrap the old four-press check was showing (`B A C B` then, `B A J C B` now) -- which is also exactly
  the matrix's own sequence.
- `state J thinking 1050` had to join the line that makes A and C busy: otherwise the "only B left, A
  and C busy" check finds J and the press moves.
- Mutation: taking `failed` out of the filter fails 9 checks -- the three about J directly and every
  sequence that now has J in it.
- `tabrail-jump` is 35 lines (max width 102, down from 105 after the header was rewrapped) and
  `test/tabrail-jump-test` 99.

## Verification

`./test/tabrail-jump-test` alone: 16 ok, exit 0, load 1.08. No other suite exercises `tabrail-jump` --
`test/tabrail-corner-test` only mentions it in a comment, and `tabrail.tmux` binds it -- so a full
sweep adds nothing this change could break, and the other files touched (README, this story) are not
executable.
