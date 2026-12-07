---
title: 'Grow the corner to work the list'
type: 'feature'
created: '2026-12-04'
status: 'done'
route: 'dispatch'
review_loop_iteration: 0
baseline_commit: '3d652e13d1c4689b085a68a8b33757873cd866d8'
context:
  - '{project-root}/_bmad-output/specs/spec-todo-list/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/corner-layout.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/brownfield.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The small corner (story 2) shows the list but Lynn cannot rank, write, finish or delete from it.

**Approach:** A click into the corner grows it to the whole list (corner-layout.md Grown) with the keyboard: select, add, edit, level, done, delete, detail by keys or a right-click menu, every change written through `tabrail-todo` (story 1). A click back into the work pane or Esc shrinks it to its small form.

## Boundaries & Constraints

**Always:** Keys: arrows or j/k select, `a` add, `e` edit, `x` done, `d` delete, `1 2 3` high, normal, low, Enter toggles the detail (origin `me` or `tabrail session <id>`, time, detail line), Esc shrinks. `a`/`e` open a one-line field (Enter keeps, Esc drops). Lynn's adds are normal, origin me, tagged with the current tab's group, with no cap. Right-click menu per item (Edit…, High, Normal, Low, Done, Delete, Show detail) and `+` on the keys row. Only the clicked tab's corner grows; shrinking returns the keyboard to the pane that had it. Selection stays on the same item when the list changes underneath.

**Never:** Drag to reorder (levels order the list), editing tags or origin, undo, changes to the small form's content.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Grow | click the corner | Grown block, keyboard in it | N/A |
| Shrink | click the work pane / Esc | Small block, keyboard back in the work pane | N/A |
| Add | `a`, "renew harbor token", Enter | normal item, tag of the tab's group, in every corner | N/A |
| Level | `1` on a low item | high, moves first, selection follows | N/A |
| Done | `x` | gone from every corner, in todo.done | N/A |
| Delete | `d` | gone, in no file | N/A |
| Detail | Enter on an agent item | origin, time, detail under it; Enter again hides | N/A |
| Menu | right-click an item, Low | low | N/A |
| Duplicate | `a` with an open item's text | field shows the refusal, nothing added | N/A |
| Underneath | an agent adds while grown | appears within 1 s, selection unchanged | N/A |
| Tall | 40 items, grown height 20 | scrolls with the selection | N/A |

</frozen-after-approval>

## Code Map

- story 2's corner program -- gains the grown form, key handling and a field; grows and shrinks its own floating pane (`resize-pane`/position) on focus.
- `tabrail.tmux:12` -- `MouseDown1Pane` selects a non-sidebar pane: the click gives the corner the keyboard; `:20` `MouseUp3Pane` sources menu files only for `@sidebar` panes: the corner needs its own branch.
- `src/menu.rs` -- menu files per row, sourced by the mouse binding (AGENTS.md: menus opened by a command ignore clicks).
- `tabrail-reader-size` -- how the reader bar grows on focus and shrinks when the tab's own pane is selected.
- `tabrail-todo` (story 1) -- every write.

## Tasks & Acceptance

**Execution:**
- [x] corner program -- grown form, keys, field, detail -- CAP-2, CAP-3, CAP-5
      (`tabrail-corner-big` the Grown block and the row menus, `tabrail-corner-keys` the terminal and
      the keys, `tabrail-corner-item` the selection, the field and the writes; `tabrail-todo show ID`
      is the one read added for the origin, time and detail line CAP-5 asks for)
- [x] grow/shrink on focus -- hooks or bindings as the reader bar does -- CAP-2
      (pane option `@corner_big`; `tabrail.tmux`'s `window-pane-changed` pokes C-g into a corner that
      takes the keyboard and Esc into one that loses it, `session-window-changed` into one left behind
      by a tab switch, both `run -C` formats that cost nothing while none is grown. Focus events were
      the first try and need the global `focus-events`, which is not ours to set: AGENTS.md)
- [x] `tabrail.tmux` + menu files -- right-click menu on corner rows -- CAP-3, CAP-6
      (`tabrail-mouse.tmux`: `MouseUp3Pane` sources a menu file for a grown corner as for a sidebar,
      and `MouseDown1Pane` now selects a corner pane. Each menu item sends `C-x ROW . KEY` back to the
      program, so no item's text is quoted into a tmux command. The corner asks for mouse reporting,
      or tmux's own pane menu takes the right press: AGENTS.md)
- [x] `tabrail-corner-test` (or a second test file) -- the matrix through SGR clicks and send-keys
      (`tabrail-corner-test-big`, 16 checks; `tabrail-corner-test`'s click check moved into it)
- [x] `README.md` -- keys, menu, grow/shrink
      (and AGENTS.md: `@corner_big`, and four pitfalls this story paid for)

**Acceptance Criteria:**
- Given a grown corner in tab 1, when Lynn switches to tab 2, then tab 2's corner is small and tab 1's is small on return.
- Given any change from the grown corner, then the list file still parses by `tabrail-todo list` and hand-written lines are byte for byte unchanged.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no new warnings
- `./tabrail-corner-test`, then `./tabrail-reader-test` (one at a time) -- expected: every line `ok`

## Review Triage Log

Layers: BH blind-hunter (14), EC edge-case-hunter (5 + 10 low), VG verification-gap (a row-by-row
audit of all 11 matrix rows, both acceptance criteria and 13 untested additions), plus two findings of
my own made while reading the diff. No intent_gap and no bad_spec, so no loopback;
`review_loop_iteration` stays 0. Three claims I disproved by experiment are recorded as `false` with
what the experiment showed. Every patch below is in the tree and the suites pass on it.

| # | Finding | Verdict | Route | Evidence |
|---|---|---|---|---|
| EC-H1, mine | The hook's `Escape` is swallowed by an open field, so a tab switch or a click into the work pane leaves the corner grown with the keyboard gone | high | patch | Breaks acceptance criterion 1 and the matrix's Shrink row. `press` only reaches `shrink` for a bare Esc with no field open (tabrail-corner-keys), and both hooks sent exactly one `Escape`. Reached by starting an add and getting distracted. The hooks now send `C-n`, which shrinks whatever the corner was in the middle of; `Escape Escape` is not the fix, because the second Esc lands inside the first's two-byte lookahead |
| EC-H2, BH2 | An arrow or a click under an open `e` field moves the selection, and Enter then writes the typed text onto a different item | high | patch | Silent, destructive, no undo: `e` on A, Down, Enter replaced B's text with A's and left A alone. `press` dispatched arrows and clicks before any `FLD` test, and `keep` resolved `$SEL` at Enter time. The field now pins its item (`FKEY`) at `e`, and `move`/`clicked` do nothing while a field is open |
| BH1 | The grown width is capped at a third of the window, so the keys row is cut on every window under 159 columns and `MAXBIG` is unreachable below 183 | high | patch | SPEC's Assumptions give the third of the window to the Small block ("Small: up to 40 columns or a third of the window … grown: up to 60 columns and half the window height"); `cap` applied it to both. `KEYROW` is exactly 53 columns, so at 120 columns the row rendered `… d delete  1 …`, losing the only on-screen hint of how to get out. `cap` now takes MAXBIG when grown, clamped by the room beside the sidebar |
| VG-3.2 | `e` and the `Edit…` menu entry have no check at all | high | patch | Confirmed: no `e` key and no `Edit…` click anywhere in the suite. The Boundaries make `e` mandatory and the keys row the tests compare against advertises it, so "every matrix row is covered" was true only because the matrix has no row for `e`. EC-H2 was living in exactly that hole. Four checks added |
| BH3 | An `ensure` beside the program computes a grown block with no selection, so an open detail's two rows are not counted and the pane is resized two rows short and back | medium | patch | `bigblock` gets `sel=0` in the `ensure` process (IDX is the program's state), so no row matches, `at` is never set and the detail rows are never emitted. Visible as a two-row flicker and two extra tmux calls per corner on every list change while the detail is open. It now counts those two rows when it does not know the row they hang under |
| BH6 | An escape sequence that arrives split falls through to `shrink`, and its tail reaches `acted`, where `1 2 3`, `x` and `d` are writes | medium | patch | `read -rsn2 -t 0.05` returns 142 and keeps the partial input, so `\e[` plus a stall became Esc-on-its-own plus plain keys; the digits of a mouse report's column and row are commonly 1, 2 or 3, so the realistic outcome is a silent level change. `drain` now reads an unrecognised or split sequence out to its final byte, and `clicked` drains a report cut short |
| BH9 | An unguarded `run -C` on every `session-window-changed`, against the SPEC's "no tmux call added to a switch" | medium | patch | The comment claimed a format and no command; `run-shell` without `-b` holds tmux's command queue (AGENTS.md's own pitfall) and the sibling hooks are all guarded. The existing no-call check could not see it: it counts only calls logged by the `tabrail-corner`/`tabrail-todo` shim, not ones tmux makes itself. Now wrapped in `if -F "#{W:#{P:#{@corner_big}}}"` |
| BH11 | The 50 ms resize wait on fd 8 fires in the watcher's `ensure` too, once per corner it resizes | medium | patch | The comment said fd 8 is "open in no other caller", but `watch` calls `tick` itself before `ensure`, so a list change that rewidths every block cost the watcher 50 ms per tab and slipped its one-second cadence. The wait is now taken only for the program's own pane |
| BH13, mine | Enter works only because the pty's `ICRNL` is on, and `C-s`/`C-q` never arrive at all | medium | patch | Probed on a throwaway server: under `stty -icanon -echo -isig`, `C-n`, `C-g`, `C-o` and `Escape` arrive as single bytes while `C-s` and `C-q` are swallowed by flow control, so a stray `C-s` in a grown corner freezes its display. `-icanon` also leaves `icrnl` alone, and neither `typed` nor `acted` has a `$'\r'` arm, so Enter would be silently dead without it. `keyed` now asks for `-ixon icrnl`. This also ruled `C-s` out as the shrink key |
| EC-M3, mine | `tabrail-todo show` prints its fields with no `tr -d "$CTL"`, unlike `list` | medium | patch | Breaks the invariant stated at tabrail-todo:23 ("an item never carries one, and none is ever printed"), which was the read-side half of story 1's escape-injection fix, and `show`'s answer is drawn straight into the pane. The write path cleans text, tag, detail and cwd, but `tabrail-todo-add` strips only whitespace from `CLAUDE_CODE_SESSION_ID`, so the origin field is the one value that can carry an escape without a hand edit. One pipe |
| EC-M4 | A text starting with `--` cannot be added from the field: the user gets tabrail-todo's usage line as the refusal | medium | patch | `keep` passed the text positionally into a parser whose `--*)` arm is `usage`. The matrix's Add row has no carve-out for the first characters, and the field is Lynn's only add path. `add` now takes `--`, and the corner passes it |
| EC-M5 | A click into the work pane followed quickly by a click back into the corner leaves it grown with the keyboard elsewhere | medium | patch | `back` tested only `pane_active`, which is 1 again for a new reason by the time the queued key is read. Fixed by the same change as EC-H1: from the hook, `back` hands the keyboard over only where the corner's window is not the one in front, which is a tab switched away from rather than one just clicked into |
| BH14a | `TripleClick1Pane` kept a `@corner` branch the rest of the change dropped, so one press in three is ignored in a grown corner | low | patch | `MouseDown1Pane` and `SEL` lost their guards here; this one did not. The guard is also redundant now, since a corner asks for mouse reporting and the binding's own `mouse_any_flag` test routes the press. Branch removed |
| BH14b | Arrows reach a small corner and inflate `IDX`, so the next grow starts on the last item | low | patch | `move` had no `BIG` test, unlike `clicked` and the printable-key arm. Gated |
| VG-§4 | `move` and `dtl` do not clear `MSG`, so a refusal outlives the next key, against the README | low | patch | Confirmed by grep: only `todo`, `acted a`/`e`, `typed` and the field-drop branch cleared it. Both now do |
| EC-L2 | A row menu's key is typed into an open field instead of acting | low | patch | The `C-x ROW .` prefix moved the selection and then fell through to `typed`. The sequence is now ignored while a field is open, and the keys-row menu sends `C-x . a` rather than a bare `a` so that it is ignored too |
| BH8b | A refusal naming a hand-typed line carries that line's tab into the keys row and breaks its columns | low | patch | `name()` quotes a hand line verbatim and the keys row is one column after another. `todo` now folds tabs out of the message |
| EC-L8 | `detail()`'s comment says `TAG session ID`, the code uses the folder's name | low | patch | Code right (it matches corner-layout.md's example), comment wrong. Comment fixed |
| BH4a, VG-3.9a | Killing a grown corner leaves the keyboard on a dead pane | **false** | — | Disproved on a throwaway server: with a floating pane active, `kill-pane` moved the keyboard to the pane that had it before the float was selected (`%1`, not the sidebar and not the dead `%2`) — exactly what `back`'s `last-pane` would have picked. `prefix t` and finishing the last item from a grown corner are both safe |
| BH1b (trailing `;`), BH-commas | A trailing `;` in the hook's command list, and the commas inside its nested `#{W:#{P:…}}` | **false** | — | Both checked on a throwaway server before I trusted the hook: `run -C ""` is a silent no-op at exit 0, a trailing `;` is accepted, and the nested loop expands to nothing while the grown corner's window is current and to `send-keys -t %0 Escape` once another is. The mechanism behind acceptance criterion 1 is sound |
| BH5, EC-L3 | Mouse reporting on every corner changes what a right press does to a small one, and loses drag-select of its text | low | defer | Confirmed against tmux 3.8's stock `MouseDown3Pane`, which takes `select-pane -t = ; send-keys -M` under `#{mouse_any_flag}`. Both changes beat what a right click used to do there, but neither is what the README describes. Recorded in deferred-work.md |
| EC-M1 | A row menu carries the item's row, so a list change while it is open moves the action to another item | medium | defer | Real and destructive, but the obvious patch does not fix it: the menu files are rewritten whenever the list changes, so an id in a stale menu is as stale as a row. It needs the draw pause the sidebar has and a corner pane has no signal for — the same missing signal behind the implementer's own "a list change redraws over an open menu". In deferred-work.md |
| EC-M2, BH8a | A hand-typed line with a tab or a control byte can be selected but not acted on | medium | defer | Confirmed at both ends. Nothing is corrupted and the file keeps its bytes, which is what todo-file.md guarantees; fixing it means changing how story 1 addresses a hand line. In deferred-work.md |
| BH7 | A grown corner survives `switch-client` and `detach-client` with the keyboard in it | medium | defer | The implementer recorded the `switch-client` half as left open. It still holds that session's current window's keyboard and corrects itself on the next tab switch there, and the acceptance criterion names a tab switch only. In deferred-work.md |
| BH12, EC-L1 | An add is tagged from the corner pane's folder when `@group` is unset | low | defer | `tabrail-tmux` sets `@group` on every window, so only the moment before that hook has run is exposed. In deferred-work.md |
| EC-L6 | A window under about 16 rows gives the grown corner fewer rows than the small one | low | defer | Unreachable on a normal terminal; no height floor matching the `MIN` width check. In deferred-work.md |
| BH10 | `$RUN` and `$MENUS` disagree with `XDG_RUNTIME_DIR` unset, so the row menus silently never open | low | defer | Already deferred from story 2 as the shared `/tmp/tabrail` finding; BH10's addition is that story 3 makes the split load-bearing for CAP-3's menu rather than only for the stamps. Not reachable on f4l002, where `XDG_RUNTIME_DIR=/run/user/1002` is 0700 and owned by the user |
| EC-L5 | SPEC says 60 columns but the code gave a third of the window | — | — | Superseded: this is BH1, patched |
| VG | 13 coverage gaps: the arrows, `clicked`'s outcome, the detail line, the `+` menu's tautology, an add's origin, `tidy`'s quoting, acceptance criterion 2's "still parses", `show` (untested and the only subcommand missing from the usage list), `e` on a hand line, and a field open across both shrink paths | medium | patch | Closed by `tabrail-corner-test-edit` (14 checks over a list written whole, so every row sits at a known index) and four `show` checks plus three usage entries in the todo suite. Two of VG's weak checks it named are now backed: `+` asserts nothing that a bare `a` would also satisfy is gone, and criterion 2 asserts every line but the hand-typed one carries seven fields and that `list` prints as many lines as the file holds |
| VG-3.5, VG-3.8, BH3-cover | The `tabrail-reader-size` change, `MAXBIG` in a narrow window, and BH3's row counting have no check | low | defer | Each is verified by reading and by the 201 passing checks, not by a check of its own. Covering the reader one needs a grown bar in a suite that has corners; the other two need a window geometry no suite creates |

### Verification

`cargo build --release --offline` clean after `touch src/*.rs`. Seven suites run one at a time, never
while a subagent was live: corner 55, reader 34, todo 32, bar 25, slot 23, shown 17, jump 15 — 201
checks, 0 failures. `git -C ~/Dev/vmConfig diff tabrail-groups.conf` shows only Lynn's own three-line
group edit before and after, so no run reached the live config. Every file stays inside the
100-line rule: `drain` went to `tabrail-corner-item`, beside the `clicked` that parses the same byte
stream, rather than pushing `tabrail-corner-keys` to 105.
