---
title: 'The per-chat done switch in the chat menus'
type: 'feature'
created: '2026-12-28'
status: 'in-review'
baseline_commit: 'b0e17cb'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-workspace-look/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** story 4 reads a chat's pane option `@notify_done`, and nothing sets it: issue #128's per-chat menu item `Tell me when it is done: on/off` was never built (SPEC CAP-5).

**Approach:** one entry in each chat menu, the sidebar's right-click menu of a Claude tab (`src/menu/chat.rs`) and the Chat section of Ctrl+Space's menu (`tabrail-menu-chat`): `Tell me when it is done: on` or `off`, the chat's current value, one press switches it. Turning it `off` sets the chat's pane option `@notify_done` to `off`, turning it `on` unsets the option (an absent option is `on`). The value comes from the one `list-panes` each menu already reads: no new tmux call per redraw, no new process. The entry follows the chat's other entries (none for a tab with no Claude; the chat menu `off` in the settings takes it away as it takes theirs) and does not depend on the gate row. The menus' cut rules for short terminals count it and their pins hold at every height.

## Boundaries & Constraints

**Always:**
- The option's name and meaning are story 4's: `@notify_done`, any pane of the window with `off` silences that window's done notification, needs you ignores it. The entry writes that option and nothing else; the gate's entries keep their keys and values.
- The press runs a tmux `set-option -p` (or `-pu`) on the chat's pane id, checked as `%N`; commands hold ids and the install dir only (the hostile-name test of `tabrail-menu-test` covers the new line); the chat is the one `Tab::chat` names, as for Push and Merge.
- Files under 100 lines; unit tests beside; the menus' shell tests extended (the entry, its press both ways on a throwaway server, and story 4's done notification then absent and present); README, AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a second place for the switch (a settings row, another option); a change to the numbers or the values of the gate's entries; a menu taller than its client.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Default | chat with no `@notify_done` | entry reads `on`; a press sets it `off` | N/A |
| Off | `@notify_done off` | entry reads `off`; a press unsets it | N/A |
| Other value | `@notify_done` is anything but `off` | reads `on` | N/A |
| No chat | tab with no Claude | no entry (or greyed with the others) | N/A |
| Menu off | settings `menu off` | none, as for the gate entries | N/A |
| Short terminal | too few rows for the entry | left out, the other entries as before | N/A |
| Split tab | several panes | the chat's pane, as for Push | N/A |

</frozen-after-approval>

## Code Map

- `src/menu/chat.rs` (`entries`, `TALL`, `extend`), `src/menu.rs`, `src/model.rs` (the field), `tabrail-menu-chat` (`CHAT_FMT`, `chat_section`), `tabrail-menu` (its cut rules and comment), story 4's reader of the option.
- Tests: `src/menu/tests`, `test/tabrail-menu-test` and the sidebar menu's shell test, `test/tabrail-notify-test`.
- Built: `src/menu/chat/done.rs` (new: `done_entry`, `TALL_DONE`), `src/menu/chat.rs` (`extend`), `src/menu/chat/review.rs` (`Chat.done`), `src/model.rs` and `model/tab.rs` (`@notify_done` as field 32, `Seat::done`), `tabrail-menu-chat` (`CHAT_FMT`, `chat_find`, `chat_done`, `chat_why`, `chat_section`), `tabrail-menu` (`build`'s third argument, `fit`'s fourth tier), `tabrail-keys.list` and README's table (key 4), `test/tabrail-menu-test-24` (the 24-row text), `test/tabrail-test-lib-menu` (`pl`); tests `src/menu/chat/tests/done.rs`, `test/tabrail-menu-test` (+ `-size`, `-more`, `-chat`, `-chat-more`), `tabrail-gate-test-menu`, `tabrail-notify-test-more`; `test/tabrail-perf-test-claude` (`CLAUDESTATE`: the spec chat's request, its own commit).

## Design Notes (rulings of the spec chat, 2026-12-29; the frozen block above is untouched)

- **A, the sidebar menu:** a separator and the entry after Review, key `0` (1 to 8 the gate, 9 Review, letters the tab's own), `Tell me when it is done: on|off`. Its height is TALL+2 (24), 25 where the Review entry is there, counted from what the menu holds (`TALL_DONE + usize::from(review)`), and Push, Merge and Review keep their keys and their 22 and 23. The press is `set-option -p -t '%N' @notify_done off` or `-pu`, the id checked as `%N` (no entry for anything else), and `set-buffer -b sidebar-refresh x`, so the label is not stale until the next frame.
- **B, Ctrl+Space:** key `4` after Review, a row in `tabrail-keys.list` and README's table (`tabrail-keys-page --readme`). The cut order in `fit` is the headings, the separator, the entry, then the note, so a client of 24 rows gets today's text, 22 rows and no `4`. `gate off` greys 1 to 3 and leaves `4` live (the frozen text: it does not depend on the gate row); no Claude and `menu off` grey all four (the greyed `4` has no reason of its own, Review's says it), so the section is four rows on every tab as it was three.
- **C, the limits (the frozen text: the chat's own pane, `off` or unset on it, nothing else; no code):** (1) another pane of the tab with `off` (a tab of two Claudes whose winner flips, or one set by hand): the hub reads every pane, the entry the chat's, so the note stays away while the label says `on`; (2) an `off` the pane inherits from its window or the global option: tmux reads it on every pane (probed on 3.8), the label says `off` and `-pu` on the pane changes nothing. Both are in README, AGENTS.md, CHANGELOG and here; the second is pinned by `tabrail-menu-test-chat-more`.
- **D, the tests** as listed in the readings; the spec chat's three hard checks: the 24-row text byte for byte as 4a66f45 made it (`test/tabrail-menu-test-24`, made by those scripts in a scratch worktree on the stand-in tmux) and every threshold on both sides with a mutant that fails it; the hostile-name and `%N` checks for the new press in both menus; `@notify_done` last in `FIELDS` (`FIELDS` is read by Rust only: `tabrail-nav` and `tabrail-jump` have formats of their own, grepped) and the ABBA the spec chat runs after the PR.

## Tasks & Acceptance

**Execution:**
- [x] The entry in both menus, the cut rules and pins, the tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the menu's text and the pane's option.
- Given every file, then none is over 100 lines.

## Implementation Notes

- **The inherited `off`:** my first wording of the limit (README, CHANGELOG, AGENTS.md) said an `off` the pane inherits from its window or the global option keeps the done note away "while the entry says on". Probed on a throwaway 3.8 (window `off`, global `off`, pane `off`: `list-panes -F '#{@notify_done}'` reads it on every pane of the window), so the label says `off` and a `-pu` on the pane changes nothing; only another pane's own `off` leaves the label `on`. The advisor caught it before the push; the three docs now name both cases and `tabrail-menu-test-chat-more` pins them (a window `off`, then key 4; another pane's `off`).
- **`@notify_done` is the last field** of the frame's `list-panes`, so a TAB inside its value is one more field and `f[DONE]` would read the text before it (`off<TAB>x` as `off`) while the hub's `#{==:#{@notify_done},off}` and the bash menu (a line with a TAB in an option is rejected) say otherwise. `tabs()` takes the switch only from a line with exactly `FIELDS.len()` fields (unit test); the earlier fields' shift on a TAB is as it was.
- **The 24-row Ctrl+Space window:** the section grows by one row, so tabrail's own entries are 23 rows and a client of 24 would have had the menu cut by tmux without a word (22 rows were whole). `fit` has a fourth tier (headings, separator, the switch, the note) and the 24-row text is the 4a66f45 text byte for byte: `test/tabrail-menu-test-24`, made by those scripts in a scratch worktree on the stand-in tmux with a lazygit on its PATH (the Review row's reason depends on it; the test makes one). One consequence: a client of 25 rows keeps the switch and loses the separator it had.
- `build` takes the switch as its third argument, `S_DONE` kept apart from `S_CHAT` (a first version cut the last line of `S_CHAT` by text, which breaks silently when a fifth entry comes).
- **`gate off` leaves `4` live** (`chat_why WHY LIVE`): the switch is no part of the gate. The sidebar's menu never checked the gate row, so there is nothing to change there.
- `notify-test-more` drives the menu's own press: `tabrail-menu` runs through a `tmux` proxy that keeps the text of `source-file`, the item's command is read back and run as `source-file -` (as tmux parses a menu item), and the hub's done note is then absent and, after the second press, present; `waiting` still tells with it off. Its helper is `donepress` (the lib has a `press X Y`).
- **Memory, found by my own perf run (two capacity effects):** the first version made the harness's `pss=` 59.2 and 59.1 MiB at 75 tabs (`TABRAIL_AGENTS= CLAUDES=10 GATEWAIT=1`) against 56.9 and 57.0 for 4a66f45, with `idle=`, `switch=` and `reader=` equal. Bisected: a base tree with only the extra field in `FIELDS` gave 59.7, the branch with the entry's text switched off 58.6. (1) `tabs()` collected a line's fields with `collect()`, whose growth doubles past 32 (33 fields held 64 slots in every `Tab`, of which a sidebar keeps one per window): `Vec::with_capacity(FIELDS.len())`, pinned by `a_tab_keeps_room_for_its_fields_and_no_more`. (2) The sidebar keeps one menu text per row of its window (`Files::write`), and 112 bytes of the switch pushed a Claude row's text over a power of two, so `push_str` doubled its capacity (probed: 1553 bytes in 2888): `extend` now `reserve_exact`s what it appends, pinned by `the_text_a_row_keeps_has_room_for_what_it_holds_and_no_more` (capacity within 8 bytes of the length at heights 22 to 46, marked and unmarked). After both: 56.0 MiB, below the base; mutants of each reserve die on its pin.
- The sidebar's threshold is pinned in `extend`'s unit tests only (heights 21 to 46, a marked and an unmarked chat); no shell test right-clicks in a resized window, as for `TALL` and `TALL_REVIEW` before it.

## Review Triage Log

Three reviewers (blind 12 findings and a handful of small ones, edge-case 8, verification-gap no gaps and 3 others) and the advisor; duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Blind, edge-case, verification-gap: README (Ctrl+Space paragraph) still says the gate off greys the Chat entries and the last of the three says why | medium | patch | reworded: no Claude or `menu off` grey all four, the gate off the first three (the switch stays), the third says why |
| Blind: `tabrail-menu-chat` header says "no Claude **and** the chat menu off" | low | patch | "or" |
| Blind: `chat.rs` header and `extend` doc do not mention the switch or `TALL_DONE`, and say Review is "two rows more" | low | patch | both rewritten |
| Blind: the entry says `on` while `Notify` is off (the default) | low | wontfix, documented | the frozen text: the label is the chat's value; README and CHANGELOG say it does nothing while `Notify` is off |
| Blind: the switch is lost on a tmux restart or a restore and kept for the next Claude in that pane; the docs are silent | medium | patch (docs) | README and CHANGELOG say it is a pane option |
| Blind, edge-case: the inherited `off` has a cheap partial fix (also `-wu`, or set an own `on`) | medium | wontfix | the frozen text writes that option on the chat's pane and unsets it; the spec chat's ruling C: no code, name both cases |
| Blind: `build` removes the entry by text surgery on `S_CHAT` | low | patch | `S_DONE` is kept apart and `build` appends it with its third argument; the 24-row fixture and the tier checks stand |
| Blind: Alt+r's chooser gets no switch, undocumented | low | patch (docs) | README and CHANGELOG: Alt+r's chooser has none (the frozen text names the two menus) |
| Blind, edge-case: at 24 rows a marked tab has Review and not the switch, a transient mark takes a persistent control; at 25 rows the separator goes | low | wontfix, documented | the spec chat's ruling A and B (others as before); README and CHANGELOG say it, `done.rs` tests pin each height |
| Blind: `tabrail-menu-test-24` is a golden that rots (no regeneration command, a data file named like a test, a commit hash) | low | patch (comment) | `tabrail-menu-test-size` says how to regenerate it; the name follows the folder's `tabrail-NAME` rule |
| Blind, verification-gap: stale label "three rows" in `tabrail-menu-test-chat`, and the check cannot see a missing row | low | patch | label, and every tab's entries counted (1 to 4) |
| Blind: the extra field's cost is unmeasured | medium | patch | one `tabrail-perf-test 75` block run, see the verification record; the spec chat's ABBA decides |
| Blind: a subshell in the gate-off branch of a script that counts its forks | low | patch | a variable; the `$(chat_line …)` of the others is the file's way and stays |
| Blind: two validators for one id (`clean` in `entries`, `%N` in `done_entry`) | low | wontfix | the frozen text asks the press for a `%N` check; the gate's eight stay as they were |
| Blind: the new unit tests exercise only `Row::Tab`; `tests.rs` is exactly 100 lines | low | false, wontfix | `tests/agent.rs` runs a `Row::Agent` through `extend` (the reviewer of verification gaps read it); 100 is the cap |
| Edge-case: a TAB in `@notify_done` (the last field) reads as `off` in the sidebar and as none in the hub and the bash menu | medium | patch | `tabs()` reads the switch only from a line of `FIELDS.len()` fields; unit test, mutants R14 and R17 |
| Edge-case: the new unit tests share temp file names (`d`, `s`) with other tests that run in parallel | medium | patch | names of their own (`done-…`) |
| Edge-case: `press()` in `tabrail-notify-test-more` redefines the lib's `press X Y` | low | patch | `donepress` |
| Edge-case: a client of 25 rows now drops the separator it had ("pins hold at every height") | low | patch (docs) | as above: README names it |
| Edge-case: forks of `$(…)` in `chat_done` and `chat_why` | low | wontfix | the same `$(chat_line …)` as every other entry of the section |
| Verification-gap: `CLAUDESTATE` is not checked to have landed (`GATEWAIT` is) | low | patch | the harness prints `CLAUDESTATE: @claude did not land on tab K` |
| Verification-gap: the sidebar's 24 and 25 are pinned in unit tests only | low | wontfix | as `TALL` and `TALL_REVIEW`; `Files::write` is unchanged |
| My own perf run: `pss=` +2.1 to +2.7 MiB at 75 tabs (a Tab's field vector held 64 slots for 33 fields, a Claude row's stored text doubled its capacity) | medium | patch | `Vec::with_capacity(FIELDS.len())` in `tabs()` and `reserve_exact` in `extend`; a unit pin each, mutants R18 to R22; see Implementation Notes |
| Advisor: the inherited-`off` wording was wrong | high | patch | see Implementation Notes |
| Advisor: run the shell tests that have not run (`extend` also serves the agents block, one more field per pane) | medium | patch | see the record |
| Advisor: Ctrl+Space `4` is a new letter, a Tools entry on `4` is shadowed | medium | patch | CHANGELOG and the PR body say so; the Tools file is not read |
| Mutant C5 (the winner chat's array without the done field) survived the first set | medium | patch | `tabrail-menu-test-chat` has a tab of two Claudes where the flagged pane has the switch off and the other folder the project line |

## Verification

**Commands:**
- `cargo test`, `test/tabrail-menu-test`, the sidebar menu's shell tests, `test/tabrail-notify-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Verification record

Builder, 2026-12-29, branch base 4a66f45. `cargo test --offline`: 750 passed in the binary's unit tests (+7 of the other target); `cargo build --release --offline` clean but for the one `legend` warning of `src/ci/open.rs` that was there. Matrix rows and what covers them: Default, Off, Other value (`src/menu/chat/tests/done.rs`: the exact text and press for no option, `off` and eight other values; `tabrail-menu-test-chat` for Ctrl+Space; `tabrail-gate-test-menu` and `tabrail-menu-test-chat-more` on real servers: a right click and key 0, Ctrl+Space and key 4, both ways), No chat and Menu off (`done.rs`, `tabrail-menu-test-chat`: greyed, four rows on every tab; `tabrail-menu-test-chat-more`: the keys do nothing), Short terminal (`done.rs`: heights 21 to 46 for a marked and an unmarked chat; `tabrail-menu-test-size` and, on real tmux at each limit, `tabrail-menu-test-more`: the third and fourth cuts, the 24-row text byte for byte), Split tab (`done.rs`, `tabrail-menu-test-chat`, `-chat-more`, `tabrail-gate-test-menu`: the winner's pane, the first without a flag, a shell pane's `off` is not the chat's). Hub: `tabrail-notify-test-more` runs the menu's own press: with `off` a done on a hidden tab makes no call and writes the mark, after the second press the next done is one call, and a needs-you notifies with it off. Shell tests, one at a time, the groups file's hash `d42e44bd9c47` the same around each: menu-test 45, menu-test-chat 25, gate-test-menu 24, notify-test 31, keys-test 13, panes-test 31, nav-test 40, hub 11, settings 32, claude 10, agents-block 22, dash-agents 37, dash 35, jump 17, jump-pane 20, split 15, shown 17, osc 15, osc-detached 4 (it failed once in the second pass, a timing check of the flood guard that this change does not touch, and passed on its rerun), perf-test-mem-test 16, panes-menu-test 6, args 11, reader 34, hub-continuum 7, gate-test-review 27, gate-test-wait 22. Mutants on the real files (restored by the runner, the tree checked clean after each set): 22 of the sidebar side (the reserves' five too: `TALL_DONE` +1 and +3, the Review term and its two guards of the height, the value test inverted, the two presses swapped, the value dropped, the empty and the non-digit id, the separator, the key, the refresh, the field read from the wrong index, the extra-field guard, the height test, the label) and 20 of the shell side (the four tiers of `fit` each dropped or reordered, `build`'s third argument ignored or always off, the done value inverted, the press swapped, the field missing from the format, from the first chat's array and from the flagged chat's, the live flag forced both ways and ignored, the entry missing, the key, the refresh, the path read from the wrong field, the greyed entry live, the gate and menu checks swapped): all killed, one (the flagged chat's array) only after a pin of its own. Perf, one run of `TABRAIL_AGENTS= CLAUDES=10 GATEWAIT=1 tabrail-perf-test 75`: one A B A at 75 tabs, the groups hash the same around each: 4a66f45 `idle=` 0.90 and 0.88, `pss=` 56.9 and 57.0 MiB, `switch=` 32 and 31 ms, `reader=` 43 and 44 ms, `hub=` 0.03; this branch as first built 0.90, 59.1, 30, 42, 0.02 (59.2 in an earlier run), after the two capacity fixes 0.92, 56.0, 29, 40, 0.03; the spec chat's ABBA decides; the spec chat's ABBA decides.

Probes on tmux 3.8, a throwaway server of its own: a window's or the global `@notify_done off` reads `off` on every pane of the window in `list-panes -F`, a pane's own `off` only on that pane.
