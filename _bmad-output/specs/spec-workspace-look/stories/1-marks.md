---
title: 'State classes and their marks'
type: 'feature'
created: '2026-12-26'
status: 'in-review'
baseline_commit: '67edfa7'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-workspace-look/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** a chat's state shows as the text of its tab's row (`✎ 1m`, `● waits`, `✓ 4m`); nothing gives it one class and one mark that the agents panel and a block can share (SPEC CAP-1).

**Approach:** `src/look/class.rs` (new, a sibling module): a pure function from a `Tab` (after `status::status` and the record's correction) to `Class::{NeedsYou, Working, Done, Idle, Failed}`: needs you is `waiting` or a blocked push or merge (`@gate_wait`, from the gate's story 5 if present: an absent option is none); working the busy states; done a `done` not yet looked at (`@finished`); idle `idle` and `◇`; failed `✗`. `mark(class, shapes)` gives a coloured dot by default (`●` in the class's colour) and, with the setting `Status marks: shapes`, a glyph of its own per class (proposal: `◆` needs you, `▶` working, `✓` done, `○` idle, `✗` failed). The agents panel (`src/agents/rows.rs`) draws the mark in front of the agent's row. A settings row `Status marks` (dots or shapes) is added to the page of spec-chat-gate's story 1.

## Boundaries & Constraints

**Always:**
- The state machine is untouched: only the result of `status.rs` and `record.rs` is read; tests for every state `status.rs` knows, a table in the test.
- The five marks differ in glyph under `shapes` (a test) and in colour under `dots`; no colour alone distinguishes shapes.
- A tab with no Claude has no class; the agents panel's rows, order and notes are otherwise as before (its pinned tests).
- Files under 100 lines; unit tests beside the module; README (the marks), AGENTS.md (the setting), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a new tmux call; touching the hook or `@claude*`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Waiting | `@claude waiting` | NeedsYou | N/A |
| Blocked push | `@gate_wait` `2;REPO`, state idle | NeedsYou | N/A |
| Working | `writing`, `running`, `thinking` | Working | N/A |
| Done unseen | `done` and `@finished` | Done | N/A |
| Done seen | `done`, not marked | Idle | N/A |
| Idle | `idle`, `◇` | Idle | N/A |
| Failed | `failed` | Failed | N/A |
| No Claude | a shell tab | no class | N/A |
| Shapes | the setting on | five distinct glyphs | N/A |
| Stale | a crashed Claude's leftover `@claude` | none (status.rs's rule `claude_any`) | N/A |

</frozen-after-approval>

## Code Map

- `src/status.rs`, `src/record.rs`, `src/agents/rows.rs` and `src/agents.rs`, `src/draw.rs` (`fg`), story 1 of spec-chat-gate (`src/settings`).
- Tests: `src/look/class/tests.rs`, `src/agents/rows/tests.rs`.

## Tasks & Acceptance

**Execution:**
- [x] The class function, the marks, the panel's use, the settings row, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the class and the mark.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-dash-test`, `test/tabrail-settings-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `src/look.rs` (the module, `KEY` and `shapes(file)`), `src/look/class.rs` (`Class`, `of(tab, now)`, `mark(class, shapes)`, `unseen`; 56 lines), `src/look/class/tests.rs` and `tests/marks.rs`; `src/agents/rows.rs` (`Entry.class`, the mark in `line`, `shapes` in `line` and `screen`), `src/agents.rs` (reads the settings file on each draw), `src/settings/rows.rs` (`Kind::Choice`, the row `Status marks`), `src/draw.rs` (the palette key `failed`: its doc line and two arms of `hex`, and `pick`, the lookup `hex` makes, taken out so a test can give it a palette), `src/main.rs` (`mod look;`, the two `use` lines made one: the file stays at 100 lines). Tests: `test/tabrail-dash-agents-test-marks` (new), `-agents-test` (the `same` helper skips the mark), `test/tabrail-settings-test` (the sixth row), the pinned row texts of `src/agents/rows/tests*.rs` (two columns more, nothing else).

Readings, taken to the spec chat before building and accepted (2026-12-28):
- **Done needs `@finished`, which nothing sets for a Claude chat** (frozen matrix: `done` and `@finished` is Done, `done` unmarked is Idle). tabrail.tmux's `pane-command-finished` sets it for a shell command of 10 s or more out of sight, `after-select-window` clears it, and `tmux-claude-state` on Stop does `state done; took` and leaves it alone. So built as written a finished chat reads idle in its mark until something writes `@finished`: the spec chat first ruled a one-line hook change (a), then withdrew it (the SPEC's constraint and the story's Never forbid touching the hook; only the owner of the spec renegotiates it) and gave the writer to story 4's hub. `unseen(tab)` is the one place, one line. No departure from the frozen text; a known gap, in README, the Check bullet and the PR.
- **Class from `@claude` and the record's correction, never `own()`** (advisor): a Claude tab with an empty `@claude` is Idle, so a failed command, a long one or the `✓` of the shell next to a chat is not the chat's class (`status::status` would return its `own()` for such a tab: pinned with a split tab). A refused push or merge (`@gate_wait`, a `Seat` runs Claude) is NeedsYou whatever the state is, a failed or working chat included (the spec's order puts needs you first); the panel's tier order is unchanged.
- **A fifth colour**: `fail` is an alias of `wait` in `draw::hex` (the same red), so under `dots` NeedsYou and Failed would not differ. One palette key, `failed` (Mocha peach `fab387`, `TABRAIL_PALETTE` may set it), is used by the mark only; `hex("fail")` is still `f38ba8` (pinned), the `✗` text keeps its colour. Story 3's themes have to name the key.
- **The agents panel always draws the mark** (a dot by default) after the `❯ ` cell and one blank: two more columns per row, the topic's room is `width - (state + group + 8)` where it was `+ 6`; every pinned row text of the panel changes by exactly that and nothing else. Under the default a waiting row reads `● ● waits` and under `shapes` a done row `✓ ✓ 2m`, because the state text starts with its own glyph: left byte for byte, the spec chat took the question for story 2.
- **`Status marks`** is the sixth row (appended: the tests index the others), `Kind::Choice(&["dots", "shapes"])`, the first the default, a value the list lacks reads as the default, and it needs nothing on the machine. The key `marks` is read by `look::shapes` (the page's `value` and the look agree: pinned over eight spellings), no bash reader knows it. The panel reads the file on each draw (about twice a second, a file read, no tmux call).
- The sidebar's frame path is untouched (no `Row`, no `draw::` change but one match arm of `hex`): nothing to pin byte for byte there; the panel's lines are pinned by the updated tests. The spec chat runs the perf ABBA.
- Baseline for every review and mutant diff: `3f2ccf7e80b78b167e732029345a044a4069d90f` (the release branch with the merge of release 12-27 in; the story's `baseline_commit` 67edfa7 is older and would include the menu and gate stories).

## Review Triage Log

Three reviewers (blind 13 findings, edge-case 5 (2 gaps, 3 claims), verification-gap 1 gap and 5 others) and the advisor's first pass. Duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Advisor: classify from `@claude` and the record only, an empty `@claude` is idle (`own()` would make a Claude Failed or Done by the shell next to it); keep the function pure with `shapes` passed in | high | patch | `of` returns Idle before `status::status` where `@claude` is empty; pinned with a split tab (active shell with a failed command, a long one, `✓`); mutant "empty @claude falls to status" killed |
| Advisor: settings tests index rows and default `["on","blocked"]`; the row is appended, `missing` must cover the new kind | medium | patch | row appended, default list takes `dots`, `Kind::Choice` out of `missing`; the page walk test counts six rows |
| Blind, edge-case, verification-gap: `unseen` reads `@finished`, which is the window's: a shell command ending out of sight in a split tab makes a done chat Done; the doc and README said the shell next to a chat is not read | high | patch | the literal matrix row, so no change of behaviour: doc comment, README, AGENTS.md and the Check say it, `finished_is_the_windows_and_a_shell_next_to_a_done_chat_sets_it_too` pins it (mutants "unseen inverted", "done never done" killed) |
| Blind, edge-case: done is unreachable for a real chat (nothing sets `@finished` on Claude's Stop); the first CHANGELOG bullet did not say so | high | patch | the spec chat's ruling: literal, the writer is story 4's hub; the first bullet carries the gap, the Check has the by-hand recipe (`tmux set -w -t WINDOW @finished 1`), README Not seen and the PR say it |
| Blind: the Check bullet has no recipe for Done, Failed or a refused push; "within a second" is not measured | medium | patch | recipes added; the test says "on the next draw" and waits 1.5 s as the sibling tests do |
| Blind: `mk` of the shell test takes the first coloured glyph, so a waiting row passes with no mark (the text starts with a red `●`) | high | patch | `mk` takes the cell after `❯ `/two blanks, and `words` pins the row's words (`● ● waits`, `◆ ● waits`, `✓ ✓ 2m`), so a missing mark fails; the shell mutant "agents panel never reads the settings file" is killed |
| Blind: `fail` and `failed` are one letter apart, `fail=` in `TABRAIL_PALETTE` is ignored (as before), only the default `fab387` was pinned | medium | patch | `pick` (the lookup of `hex`) is taken out so a test gives it a palette: `failed=` works, `fail` is `wait`'s (mutants "failed key not allowed", "fail no longer wait" killed); README says `wait` is waiting and a failed row's text; the name `failed` is the spec chat's yes |
| Blind: red `f38ba8` and peach `fab387` are adjacent hues under dots | low | wontfix | the colours are Mocha's own and the spec asks for a difference in colour, which the test checks; `shapes` is the setting for a reader that needs more, and story 3's themes choose the colours |
| Blind: `▶`, `◆`, `○` have an ambiguous width, `chars().count()` is the width rule | low | note | README Not seen says so; the glyphs are the SPEC's proposal (open question 2) |
| Blind, verification-gap: `shapes = true` has no Rust test at the panel | medium | patch | `shapes_draw_a_glyph_per_class_in_the_same_columns_as_the_dots` (glyphs, same width, `screen` too); mutants "panel shapes not passed on", "panel line ignores shapes" killed |
| Verification-gap: a refused push on an idle or working chat is only tested through `of()`, the panel's use is unchecked | high | patch | `a_refused_push_on_an_idle_or_working_chat_reads_needs_you_in_its_own_tier` (mark colour, tier order, note) and a shell check with `@gate_wait` set on a working chat; mutants "panel class always idle", "panel mark in the state colour" killed |
| Blind, edge-case: the settings popup (`-h 24`, 22 rows) has no headroom: the worst page is now exactly 22 lines and the next row cuts the line of keys | medium | patch | `the_page_fits_the_popup_in_its_worst_case_and_shows_the_status_marks_row` fails the day a row is added (mutant "seventh row" shows the page tests failing); story 3 and 4 add rows and have to raise `-h` in `tabrail-settings` first: said to the spec chat |
| Blind: the new row has no preview of `shapes` | low | wontfix | the README and the Check name the glyphs; a per-row hint is the page's own story |
| Blind: field numbers 7 and 10 read in `class.rs`, `FIELDS`' comment names two readers | low | patch | `CLAUDE` and `FINISHED` consts with a compile-time assert as `MULTI` has; the comment names `look/class.rs` |
| Blind: `of` repeats `status::status` per row and matches kinds by text, a new kind would be idle | low | wontfix | a few string operations per Claude tab twice a second; the kinds are the closed set `status.rs` documents (`busy`, `wait`, `done`, `fail`, `dim`) and every state of it is in the table test |
| Blind: mark and order are two encodings; `stories.yaml` untouched | low | note | the order stays as the story says; the hand-off to story 2 is in the notes and the spec chat's list |
| Blind: `main.rs` use lines folded (the spec chat's yes); `settings::rows` imports `look::KEY` and `look` imports the settings file: a cycle; the panel reads the file with three env reads each draw | low | patch | the row's key is a literal as the other rows' are, the test pins `look::KEY == row.key`; the per-draw read is the spec chat's yes (a file read, no tmux call) |
| Blind: Tasks checkbox open, notes said "two existing lines" of `draw.rs` | low | patch | `[x]`, the notes name the doc line, two arms and `pick` |
| Edge-case: `of` returns Idle for a chat with no `@claude` whose row reads `⏱` or `✗`: mark and text can disagree | low | note | README and AGENTS.md say it (a chat with no state yet reads idle even where its row shows the shell's `⏱`) |
| Edge-case: `src/draw.rs` is 118 lines (122 now), `main.rs` and two test files are exactly 100 | low | note | `draw.rs` was over before and the palette is story 3's to move (themes, one source); the other files are at the limit as before, none grew |
| Verification-gap: `Kind::Choice` rendering and `Page::switch` have no Rust test | low | note | the page test shows the row's state and the shell test drives Enter (mutant "Status marks Enter stuck on dots" killed by `tabrail-settings-test`); `missing`'s `!matches!(Feature)` is an equivalent mutant (the row needs nothing) |

## Verification record

- `cargo test --offline`: 667 passed and 7 (the second binary), the class table (every state `status.rs` knows, the four record corrections, the split tab with a failing shell, the gate mark over every state), the marks, the panel's rows (dots and shapes, the gate mark on idle and working chats, the two columns), the page (six rows, the worst page 22 lines), the settings row and the palette key. `cargo build --release --offline` clean (one warning, `legend` in `src/ci/open.rs`, is older).
- Tmux tests one at a time on throwaway servers, the groups file's hash `d42e44bd9c47` the same around each: `tabrail-dash-agents-test` 37 (with the new `-marks`: dots in each class's colour, the row's words so a missing mark fails, a refused push on a working chat, `marks shapes` and back), `tabrail-dash-test` 35, `-arrows-test` 32, `-grow-test` 69, `tabrail-settings-test` 24 (the sixth row, Enter, the bash reader), `tabrail-gate-test-wait` 22 (its panel checks read the count, the note ends in `…` two columns earlier), `-review` 27, `-menu` 22, `tabrail-jump-pane-test` 20.
- Mutants of every pin on the real files (committed first, the file restored by `git checkout --`): 42, all killed by real FAILs: the guard of a tab with no Claude, the gate mark (ignored, only on idle), the empty `@claude`, each arm of the match (wait, busy, fail, done always, done never), `unseen` inverted, the time `status` is asked at, `shapes` ignored or always on, each glyph and each colour of the five, the failed colour as `fail`, the panel (class always idle, the topic's room, the mark in the state colour, no blank, `shapes` not passed on), `look::shapes` always or inverted, the key renamed in the look or the row, the list reversed, `Kind::Choice` stuck, a seventh row (the page height), the palette key (not allowed, default changed, `fail` no longer `wait`), and at shell level the panel never reading the settings file and Enter stuck on `dots`. One equivalent, not run: `missing`'s `!matches!(Feature)` against `matches!(Value)` (the row needs nothing).
- Scrub: the added lines have no real host, repo or proxy names, no personal names and no pronoun for a person; files under 100 lines but `src/draw.rs` (118 before, 122 now: the palette moves with story 3), `main.rs`, `agents/rows/tests.rs` and `agents/select/keys.rs` stay at 100 or under; the frozen block is unchanged.
- Not run here: the perf ABBA (the spec chat's: `DASH=1 test/tabrail-perf-test 5 75`; the sidebar's frame path is untouched, the agents panel reads the settings file on each draw).
