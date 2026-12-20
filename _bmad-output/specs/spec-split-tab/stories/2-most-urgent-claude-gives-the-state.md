---
title: 'The most urgent Claude gives the tab its state'
type: 'feature'
created: '2026-12-19'
status: 'done'
baseline_commit: 'f0dea8d0789edc5857b2887ba5bdbba4829a18bf'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-split-tab/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The Claude state hook writes window options, so two Claudes in one window overwrite each other and the row shows whichever spoke last (GitHub issue #94).

**Approach:** Each Claude writes its own pane options; the window's `@claude*` options, which the sidebar, Alt+0 and the tree read, become the most urgent pane's. A window with one Claude behaves exactly as today.

## Boundaries & Constraints

**Always:**
- The hook is `~/Dev/vmConfig/tmux-claude-state` (74 lines, her live config): it keeps its one tmux client per event and reads nothing first for a window with one content pane (the collected `set` commands, `if -F` conditions in the tmux command list, formats for the decision). Per event it sets the same options `-p` on `$TMUX_PANE` as it sets `-w` today (`@claude`, `@claude_at`, `@claude_since`, `@claude_took`, `@claude_error`) and the window options become those of the winning pane: waiting, failed, done, working (thinking, writing, running, reading, searching, delegating), idle, ties by the oldest `@claude_since`. If the format language cannot decide the winner without reading the other panes, one `list-panes` read is allowed only when the window has two or more content panes (`#{window_panes}` minus the sidebar, reader/slot and corner), and the notes say so.
- `SessionEnd` unsets the pane's options and the window's become the next winner's, or unset when none is left. `@claude_waits` and `@finished` (written elsewhere: read `~/Dev/vmConfig/tmux-claude-state*` and `~/Dev/tabrail` for every writer of `@claude*`, `@finished`) follow the same rule or stay window-level as they are, whichever the code shows is right; say which in the notes.
- All existing tests (`tmux-claude-state-test`, `-test-turns`, tabrail's `tabrail-claude-test`) stay green unchanged; new cases: two Claudes (one waiting, one working: the window waits; the waiting one ends: the window works; both done: the older `@claude_since` wins; one `SessionEnd`: the other's state), three Claudes, a window with a shell and one Claude (as today), a pane killed without `SessionEnd` (a stale pane option is ignored when its pane is gone: the window option is recomputed from live panes at the next event). Stub `claude` and a throwaway server only.
- vmConfig flow: `lde/` branch, PR, `gh pr merge --merge`, `git switch main && git pull --ff-only`, her `tabrail-groups.conf` untouched (hash around the tests). tabrail repo: README and CHANGELOG lines (the hook is in vmConfig: say what it now writes), the story's notes.

**Never:** a second tmux client per event, a change to the states themselves (spec-claude-stale-state's rules), breaking `@claude*` as window options for a one-Claude window, a real Claude.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| One Claude | as today | window options as today | N/A |
| Two, one waits | waiting and thinking | window `@claude` waiting, its `@claude_since` | N/A |
| Both done | two `done` | the older since | N/A |
| One ends | `SessionEnd` of the winner | the other's state | window unset if none |
| Pane gone | killed, no `SessionEnd` | recomputed at the next event | N/A |

</frozen-after-approval>

## Code Map

- `~/Dev/vmConfig/tmux-claude-state` (:19-27 the collected `set -w` helpers `setw`/`unsetw`/`state`/`turn`/`took`, :29-74 the events), `tmux-claude-state-test`, `-test-lib`, `-test-turns`; `~/Dev/vmConfig/tmux-formats.conf` (the Tab tree reads `@claude`); tabrail `src/status.rs` and `tabrail-jump` (readers of `@claude`, `@claude_waits`), `test/tabrail-claude-test`.

## Tasks & Acceptance

**Execution:**
- [x] `tmux-claude-state` -- per-pane options and the window's winner
- [x] `tmux-claude-state-test-turns` (or a new `-multi` file) -- the matrix
- [x] tabrail: README, CHANGELOG, story notes

**Acceptance Criteria:**
- Given two Claude stubs in one window, when their hooks run in any order, then the window's state is the most urgent pane's and a one-Claude window is unchanged.
- Given the tests, then all of vmConfig's `tmux-claude-state-test*` and tabrail's `tabrail-claude-test` are green, her groups file unchanged.

## Verification

**Commands:**
- `~/Dev/vmConfig/tmux-claude-state-test`, `-test-turns`, the new multi file; tabrail `test/tabrail-claude-test` and `tabrail-jump-test`; `git -C ~/Dev/vmConfig status` clean but for her `tabrail-groups.conf` -- expected: no FAIL.

## Implementation Notes

- **Two PRs.** vmConfig `lde/claude-state-per-pane` (the hook, `tmux-claude-state-winner.conf`, `tmux-claude-state-test-multi`, `-multi-more`, `-multi-lib`, one row of `setup.md`; not merged by the builder) and tabrail `lde/split-tab-2-most-urgent-claude` (`status::row_status`, README, AGENTS.md, CHANGELOG, two checks in `test/tabrail-split-test`, these notes). The `idle` give-way is its own commit with pinned tests, as the spec owner asked.
- **The deviation, accepted by the spec owner before the hook was written: the pane options are `@pclaude`, `@pclaude_at`, `@pclaude_since`, `@pclaude_took`, `@pclaude_error`, not the window's names.** The frozen text sets the same names `-p`. tmux looks a user option up pane first, then window, in every format: with the window's `@claude waiting` and the active pane's own `@claude thinking`, `list-panes -F '#{@claude}'`, `list-windows -F` and `display -p -t WINDOW` all say `thinking` (tested on tmux 3.8). The sidebar (`tabs()` reads the active pane's line), Alt+0, the agents panel and the Tab tree would show the active Claude's own state, not the winner's; and a pane inherits the window's value, so a loop over panes reads a shell as holding the window's state. Different names fix both. README and AGENTS.md say so.
- **How the hook works.** One tmux call per event, as before. `dual()` keeps each command twice: `W`, the window's commands exactly as the old hook sent them, and `C`, the same for the pane's `@pclaude*`. `if -F` on `#{||:#{@claude_multi},#{n:OTHERS}}` (OTHERS: the other panes of the window with an `@pclaude` that still run `claude`) chooses: nobody else, no flag: `W`, then a mirror that copies the window's five options into the pane's (so a Claude already running when the hook is updated, and a first Claude about to get company, hold complete values); otherwise `C` and `source-file -q -t PANE tmux-claude-state-winner.conf`, then the redraw buffer once more (the client reads the file, so other clients run in between). No `list-panes` read, no second client: tmux has no `min`, so the winner file makes tmux write the comparison as commands (`run-shell -C` over `#{P:}`, one `if` per live pane against the best so far), then copies the winner's five values (`if -F "#{!=:VALUE,}"`: a value starting with `0`, like `took` `0s`, is false for `if -F`), and sets `@claude_multi` to the winner's pane id while two or more Claudes run (unset when one or none is left, so a one-Claude tab gains no option and a pane killed with no `SessionEnd` is dropped at the next event). Ranks: waiting, failed, done, the six working states, idle; a tie goes to the oldest `@pclaude_since`, and a pane without one loses every tie. `@claude_error` is free text: it reaches tmux as an argv element (staged in the pane's option) and leaves by `set -F '#{@pclaude_error}'`, never inside a command string; a trailing `;` is escaped for tmux's argv splitting.
- **Where a missing file leaves things.** `source-file -q`: a tab with one Claude never reads the file, so it is written as before whatever the file's state; a tab with two keeps its window options as they were until the file is back (the pane's own options are still written). A winner pick that fails (no `@claude_pick` while a live Claude exists: a race, a tmux that parses differently) leaves the window as it was and never blanks it.
- **`@claude_waits` and `@finished`.** `@finished` is written by `tabrail.tmux` (`pane-command-finished`, cleared by `after-select-window`), window level, never by the hook: it stays. `@claude_waits` has no writer: not in the hook, not in vmConfig, not in tabrail (`grep -rn` over both, `git log -S claude_waits` over the hook is empty); `tabrail-jump` and the agents panel only read it, so every tab is "none" and Alt+0 goes by index. The README said "from the Claude state hook"; it now says nothing writes it. Left unbuilt: out of this story.
- **`idle` gives way** (`status::row_status`, used by `row.rs` only): when the window's state is `idle`, the plain `◇` is what `status` returns and the active pane is not `claude`, the row shows what the active pane has (`⏱`, `✓`, `✗`); a shell with nothing to show keeps `◇`; a record-corrected idle (`⚙ shell`, `⧉ agents`, the `◇` of a turn the record ended) is left alone. The agents panel keeps calling `status`; a pinned test shows the two differ in exactly the idle-winner, active-shell-with-something case and agree in every other state.
- **Hook time**, one Claude, 300 runs of `PreToolUse` and `Stop` alternated, ABBA twice, the old hook against this one on a throwaway server: median 9.33 to 9.54 ms before (9.4), 9.81 to 10.27 ms after (10.05), p90 10.5 to 11.6 against 11.1 to 12.2 ms: +0.6 ms. A window with two Claudes: 10.6 and 10.9 ms. Almost all of it is bash, jq and the tmux client starting.
- **Limits, documented, not built.** (1) With two or more Claudes `record_pane()` is empty (a record is judged against the window's `@claude_at`, which is one pane's): a Claude left `waiting` by Esc at a permission prompt pins the window until its next event, and the session record cannot correct it as it would for one Claude. A fit for split 3, which reads `@claude_multi` anyway: the record of the winner's pane. (2) A Claude that died in a pane that lives on keeps its `@pclaude*`; it is ignored while the pane's command is not `claude`, but SessionStart clears neither its `@pclaude_since` nor `@pclaude_took`, and for the moment before the new session's SessionStart a `claude` of any kind in that pane counts again with the old state. (3) A Claude whose pane command tmux does not read as `claude` (a wrapper) is never a candidate in a tab with two Claudes, as the sidebar's `claude_any` never counts it; with one it is written as before. (4) A tie goes to the oldest turn (`@pclaude_since`, the story's rule), not to the Claude that has waited longest; Alt+0's order within the first tiers is by `@claude_waits`. (5) The hook finds the winner file by `${0%/*}`: invoked by an absolute path, as settings.json does; a bare name or a symlink finds none and a two-Claude tab keeps its window options. (6) A pane id that is not `%N` makes the hook exit before any tmux call. (7) At the update, a Claude already running has no pane options: its first event copies the window's into them, except when another Claude's pane options already exist, in which case the turn that was running may restart its clock. (8) While the sidebar holds the keyboard `tabs()` keeps the first pane's line, so `row_status` judges that pane as the active one. (9) Two hooks of one tab at the same time share the scratch options `@claude_best` and `@claude_pick`; three writers at 80 events each, six rounds, with a poller sampling the window: no blank, and a lost race leaves the window as it was until the next event.
- **Verification:** `cargo test` 413 + 7 (was 406 + 7). vmConfig hook tests `tmux-claude-state-test` 33, `-test-turns` 16 (both unchanged), `-test-multi` 19, `-test-multi-more` 21: all ok, `tabrail-groups.conf` hash the same before and after. All 47 `test/*-test` of tabrail, one at a time, rc 0, none empty, no FAIL, hash unchanged around each (`tabrail-split-test` 15 checks, `tabrail-jump-test` 17, `tabrail-claude-test` 10, `tabrail-dash-agents-test` 29). 31 hand-made mutants of the hook and the winner file (rank order, ties, the claude gate, the flag, the mirror, `0s`, the error text, the pane id, the second redraw, the file path), run once more against the committed tests: all 31 killed, groups hash the same before and after. Perf, `tabrail-perf-test 5 75` alternated ABBA twice, this branch against the release tip, both arms with the new hook (`HOOK` exported for both), so it measures the sidebar change (`row_status`) only: switch median 28 ms on both (head 27, 28, 28, 28; base 28, 28, 28, 29), switch max as measured head 36, 39, 39, 48 ms and base 36, 39, 40, 46 ms (run to run noise, no step), idle 0.65% head and 0.65 to 0.68% base, all rc 0; the groups hash was checked before and after the series, not between runs. The hook's own cost is the 300-run measurement above (9.4 to 10.05 ms).

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the story's notes (`@claude_waits`, `@finished`, hook time) did not exist yet (gap: high) | high | patch | this section; the README sentence on `@claude_waits` corrected |
| the redraw buffer is set before the winner file has run, so a sidebar reading at once meets the old state (blind: medium, edge: medium) | medium | patch | the redraw is set again at the end of the shared branch; a control client counts two buffer changes for two Claudes and one for one, and a mutant that drops it is killed |
| scratch options shared by two hooks of one tab could blank it (edge: high, a guess about tmux) | medium | patch, document | measured: 6 rounds of three concurrent loops, 80 events each, a poller sampling: no blank; the pick failing now leaves the window as it was (a mutant is killed); a burst test; unique names would need the file inlined, not built (limit 9) |
| a failed pick blanks the tab's state (blind: medium-low) | medium | patch | the five copies and the flag only when a winner exists or no live Claude does |
| a non-numeric `@pclaude_since` breaks the key (blind) | low | patch | `m/r:^[0-9]+$`, else none; a test and a mutant |
| `>=` compares strings: ten Claudes, "10" below "2" (blind: low) | low | patch | `e|>=`; a test with ten stand-in Claudes and a mutant |
| `$err` ending in `;` is a separator to tmux (blind, edge: low) | low | patch | escaped as `\;`; the test's text ends in `;` and holds a comma |
| `$P` from a session record goes into command strings (blind, edge: low) | low | patch | only `%N`; a test with a command in the id |
| `M` not initialised, an exported `M` breaks the window branch (blind, edge: low) | low | patch | `M=`; a test with the hook's variable names exported |
| `%hidden` names LIVE, KEY... land in tmux's global environment (blind, edge: low) | low | patch | `CS_` prefix |
| raw newline inside the `run-shell -C` string (edge: low) | low | patch | commands separated by `;` |
| `@claude_at` of the winner never asserted (gap: medium-high) | medium | patch | asserted in the two-Claude and both-done checks, a mutant `A1`-like is killed |
| `old()` has no second-boundary guard: `5m0s` checks flake (gap, edge: medium) | medium | patch | `ago()`'s guard |
| the agents panel keeping Claude's state is pinned at function level only (gap: medium) | medium | patch | a test through `agents::rows::list` |
| the `field(7) != "idle"` guard and the live `⏱ ✓ ✗` wins untested (gap: medium) | medium | patch | a thinking state with a record that says idle; `@finished` makes `✓` in the split test; the timer and `✗` at unit level |
| SessionEnd of a loser, and the last end's pane options, untested (gap: medium-low) | medium-low | patch | checks added |
| a vacuous "no error on its next turn" check; thin ties; the three-pane steps without `ran` or the flag (gap: low) | low | patch | the pane's error asserted; waiting and working ties in both orders; `ran` and the flag on the steps |
| the missing-winner-file test cannot show `-q` at work (gap: low) | low | patch | labels say what is proven (the one-Claude path never reads the file; the two-Claude window is left as it was) |
| README said the pane options exist "with several Claudes", the carry-over was claimed whole (gap, blind: low) | low | patch | each Claude writes them; "carries over at its next event" with its exception |
| stale wording in `model/tests.rs` and `status/tests/split.rs` (gap: low) | low | patch | reworded |
| a session record cannot correct a stale `waiting` with two Claudes (edge: medium) | medium | document | limit 1, offered to split 3 |
| a stale `@pclaude*` of a restarted Claude (blind, edge: low-medium) | low | document | limit 2 |
| a Claude not named `claude` by tmux is invisible in a two-Claude tab (edge: low) | low | document | limit 3 |
| waiting ties by oldest turn, not by longest wait (blind: low) | low | document | limit 4, the story's rule |
| `${0%/*}` finds the file by path only (edge: low) | low | document | limit 5 |
| `row_status` while the sidebar has the keyboard (blind: low) | low | document | limit 8 |
