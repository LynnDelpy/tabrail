---
title: 'Drag a tab with a ghost'
type: 'feature'
created: '2026-12-03'
status: 'done'
baseline_commit: '1093a8124d456f59b4ca79fbcdf5fb69a7b0ea91'
route: 'dispatch'
review_loop_iteration: 3
context:
  - '{project-root}/_bmad-output/specs/spec-drag-drop-tree/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-drag-drop-tree/tree-layout.md'
  - '{project-root}/_bmad-output/specs/spec-drag-drop-tree/brownfield.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The sidebar sees only press and release, so nothing shows while a tab is dragged, and the release decides before/after by drag direction: tabs land next to, not where, the user aimed.

**Approach:** Track left-button motion. From the first motion off the pressed row, the tab's row leaves its place and its ghost (the tab's row in reverse video, with the receiving group's guides) sits at the pointer's row, the list opened around it, the receiving group's header lit. The release puts the tab exactly there; a release where it started, or a drag that ends outside the sidebar, changes nothing and leaves no ghost.

## Boundaries & Constraints

**Always:** The ghost's spot comes from the row above it in the list without the tab: a tab of G → right after that tab in G; G's unfolded header → G's first tab; G's folded header → last in G, G stays folded, its count grows. A row whose above-row is blank or the top leaves the ghost where it last stood. Lit header: its tint band at the guides' brightness (story 1). Every row shown at the press stays shown during the drag. Motion events redraw with `draw::changes` only and run no process and no tmux command; tmux is asked on the press and the release only. A press and release on the same row with no motion off it is a click (go to the tab). Nothing switches tabs before the release (AGENTS.md).

**Never:** Ghosts for group drags (story 3; group drags keep today's release rules), keyboard cancel, autoscroll, a ghost in the other sidebars, dragging into another session.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Into after | Zug's tab dragged to the row under Köniz's `~` tab | ghost there with Köniz's guides, Köniz's header lit; release: `@group` Köniz, window right after Köniz's tab | N/A |
| First | dragged to the row under unfolded EDK's header | release: EDK's first tab (window before EDK's first) | N/A |
| Folded | dragged to the row under folded Biel | release: `@group` Biel, Biel still folded, `2 tabs` | N/A |
| Empty group | group with no own tabs, only subgroups (Kunden), row under its header | release: `@group` Kunden, no move-window | N/A |
| No spot | pointer on a top-level header with a blank row above it | ghost stays at its last spot; release there | N/A |
| Back home | dragged two rows down and back to its own row, released | nothing runs, screen as before the press | N/A |
| Out | dragged into the neighbouring pane, released there | nothing runs, the sidebar shows no ghost | N/A |
| Click | press and release on a tab row without motion | goes to that tab, as today | N/A |
| Default | dragged under Default's header | joins Default | N/A |

</frozen-after-approval>

## Code Map

- `src/main.rs:46` -- `\x1b[?1000h` (press/release): becomes button-event tracking `?1002h`; mode off on exit if it is switched off today. 99 lines; every wake runs `display -p` and `list-panes` before drawing, then handles clicks: motion needs a path that redraws from the last frame's tabs, groups and screen. Split the loop body out to stay under 100.
- `src/input.rs:25` -- keeps buttons 0 and 2 only; left motion arrives as button 32 with `M`.
- `src/drag.rs:21` `left()` -- `drag: Option<(row, col, Row)>` from the press; release → `drop_on` (tab: `set -w @group`, `move-window -a/-b`, `move-window -r`, refresh). The new spot replaces the direction rule for tabs.
- `src/draw.rs` `Screen { lines, rows }` and `src/row.rs` `tab()` -- the ghost row is `row::tab` with the receiving group's guide prefix (story 1), reverse video.
- `src/shown.rs:39` `wait()` -- returns as soon as clicks are pending, also while the tab is hidden: "hidden" must come from the view's state, not only the wake.
- `tabrail.tmux:12-17` -- `MouseDown1Pane` sends to a sidebar without selecting it; `MouseDrag1Pane` → `send-keys -M` when `mouse_any_flag`; `MouseDragEnd1Pane` → `send-keys -M -t =`. tmux 3.8 defaults: `MouseDown1Border` `select-pane -t =`, `MouseDrag1Border` `resize-pane -M`, `MouseDown1Status` `switch-client -t =`, no `MouseDrag1Status`. A second press within the double-click time fires `SecondClick1…`, not `MouseDown1…`; probed on a throwaway server (2026-12-04): a double click is `MouseDown1Pane`, `MouseUp1Pane`, `SecondClick1Pane`, `MouseUp1Pane`, `DoubleClick1Pane`, a triple click the same with `TripleClick1Pane` in place of `DoubleClick1Pane` and a further `MouseUp1Pane`. So every left release reports `MouseUp1…` as well, but the second and third press replace `MouseDown1…`. The ten `…1Control0-9` locations exist only with `pane-border-status` on (off in the user's config).
- tmux 3.8 reports a drag's moves over another pane to no binding (attempt 2's probes): a drag is seen leaving only on the 1-column border or the status line, and a fast pointer can skip the border; its release goes to wherever it ends.
- `~/Dev/vmConfig/tmux-mouse.conf` -- sourced after tabrail.tmux (live config); rebinds root `MouseDragEnd1Pane`, `MouseDragEnd1Border` and copy-mode-vi's `MouseDown1Pane`, `MouseDragEnd1Pane`, `MouseDragEnd1Border`, each copying the active pane's kept selection (`copy-pipe-no-clear`). A pane stays in copy mode after a mouse copy, so its next press goes to copy-mode-vi's binding, never the root one.
- `brownfield.md` "Mouse" -- tmux reports the drag end to the pane under the pointer.

## Tasks & Acceptance

**Execution:**
- [x] `src/input.rs` -- left motion (32) becomes a drag event with column and row -- CAP-2
- [x] `src/main.rs` + new files for the loop step -- `?1002h`; motion redraws without tmux calls; a turn holding a left release acts on the frame last drawn before asking tmux; a held drag ends on a frame whose mark is not `1` or once the view is hidden; the 1 s tick pauses only while a ghost shows -- constraint, CAP-5
- [x] `src/ghost.rs` (new) -- from the press frame and the pointer row: lines and rows with the grabbed tab's row (the pressed row, when a tab is drawn twice) removed, the ghost inserted, the header lit (every foreground after its arrow dark #1e1e2e); the spot (group, before/after which tab, or none), never the dragged tab itself; a spot kept from an earlier frame whose row is gone falls back to home, and the drag ends when the dragged tab's own row is gone from the frame -- CAP-2, CAP-4
- [x] `src/drag.rs` -- release applies the spot; same spot as the start or no motion off the row: nothing or the click -- CAP-4, CAP-5
- [x] `tabrail-mouse.tmux` (sourced by tabrail.tmux) -- the drag mark as in Design Notes, `TripleClick1…` marked like `SecondClick1…` -- CAP-5
- [x] `~/Dev/vmConfig/tmux-mouse.conf` -- its overriding press and release bindings follow the mark as in Design Notes, no copy while it is set; committed on branch `lde/sidebar-drag-mark` there (not pushed by the build) -- CAP-5
- [x] `src/ghost/tests.rs`, `src/drag/tests.rs` -- the matrix rows on built screens; reorder within one group; a stale spot; the grabbed row gone; a tab drawn twice grabbed on its second row; the ghost row's bytes (reverse video kept past the row's own reset); a motion never replacing the stored press
- [x] `tabrail-tab-drag-test` (+ `-mark`, each under 100 lines) -- the matrix through SGR press, motion `\e[<32;C;RM` and release; a release on a row other than the last move's; copy and resize after a sidebar click and drag; out over the border, over the status line, and by key; out skipping the border (a move from column 20 straight to 40) and a release right after leaving (no settle), each: no ghost, nothing run, the mark `out` until the next press; a drag started by a second click over the border: no resize, no ghost after; a double click on a sidebar row: the clock still ticks and no mark is left, and a drag in a pane after it copies; a drag started by a third click over the border: no resize, no ghost after; a release the sidebar never sees (`\e[<4;C;Rm`, a modifier bit) ends the drag by the next frame; one server without vmConfig's mouse config: a sidebar drag let go in a pane copies nothing and leaves no ghost; a sidebar drag let go while a copy-mode pane keeps a selection: nothing copied; `copy-command` overridden so nothing reaches the user's X selection
- [x] `README.md` -- mouse bullet for tabs: ghost, where it lands, cancel, the clock and the group timers paused while a ghost shows; group drags leaving the sidebar end with nothing too; re-source tmux.conf after updating; a config binding the left button's press, second or third click, drag or release keys before or after tabrail.tmux keeps the mark as tabrail-mouse.tmux does, which reproduces tmux 3.8's defaults; the Files table naming where each new file's tests are

**Acceptance Criteria:**
- Given a drag in progress, when a tmux change (a tab's title) triggers a redraw, then the ghost stays at the pointer's row.
- Given a completed drop, when every sidebar redraws, then all of them show the tab at its new place.
- Given 50 motion events in one drag, then tmux receives no command between the press and the release.
- Given a click or a drag in a sidebar, when a content pane (in copy mode or not) is then pressed and dragged, then it copies as it would without tabrail.
- Given a tab drag ending anywhere outside its sidebar, however fast the pointer left, then the sidebar shows no ghost, nothing runs and nothing is copied.

## Design Notes

The drag mark, global `@sidebar_drag`: `1` from a press in a sidebar; `out` once that drag is seen outside the sidebar or let go anywhere outside it, kept until the next press; unset on every other press and on a release over a sidebar. Unsetting a mark that was set also touches `sidebar-refresh`, except on the release a sidebar is handed itself: a sidebar drawing a ghost waits for tmux without a tick, so that signal is what makes it read the cleared mark and end the drag, but on its own release the redraw would race the click to the frame the drop is placed on (`@tabrail_no` holds the signalling form, for configs that rebind these keys).
- Press: `MouseDown1Pane`, `SecondClick1Pane` and `TripleClick1Pane` over a sidebar set `1` before passing the press on (the second and third press replace `MouseDown1…`); every other left-button press location unsets it, keeping what tmux 3.8 does there.
- Drag: `MouseDrag1…` outside a sidebar while it is `1` runs OUT (`out` and `sidebar-refresh`); while it is set, a drag outside neither copies nor resizes. tmux 3.8's own modified drags (`M-MouseDrag1Pane` and `-Border` move a pane, `C-MouseDrag1Pane` and `-Empty` open one, `C-MouseDown1Status` swaps a window) take the same treatment, or a modifier pressed mid-drag hands the moves to that overlay instead.
- Release: `MouseUp1…` / `MouseDragEnd1…` over a sidebar pane pass it on, then unset. Anywhere else while the mark is set: OUT if it is `1`, and nothing else (not passed on, nothing copied); while unset: what tmux 3.8 (or vmConfig) does there. tmux binds no modified release at all, so the `S-`, `M-` and `C-` forms of both keys are bound to the same branches (tabrail-mouse-mod.tmux, with every modified drag): a drag let go with a modifier down would otherwise leave the mark `1` and the ghost stuck. `src/input.rs` masks the bits off a move and a release, so a modifier pressed mid-drag neither freezes the ghost nor loses the drop.
- vmConfig's overriding bindings follow the same rules; to keep one source, they may run a command tabrail-mouse.tmux keeps in an option.
- The sidebar ends a held drag (no ghost, nothing on its release) when a frame reads anything but `1`, or when the view is hidden. `out` is one such value; so is unset, which is what a release reports once it has passed the event on. The release over a sidebar is acted on before that frame is asked, so it still drops the tab. This is the only end rule: a left button event no binding and no mark covers (a `…1Control*` location, a release whose SGR carries modifier bits and `input.rs` drops, a key tabrail does not bind) ends the drag at its next frame instead of holding it.

## Verification

**Commands:**
- `cargo build --release --offline && cargo test --offline` -- expected: no new warnings, tests pass
- `wc -l src/*.rs src/*/*.rs` -- expected: every file under 100
- `./tabrail-tab-drag-test`, then `./tabrail-tree-drag-test` (one at a time) -- expected: every line `ok`
- `git -C ~/Dev/vmConfig log -1 lde/sidebar-drag-mark -- tmux-mouse.conf` -- expected: the mark commit; `tabrail-groups.conf` there untouched by it

## Spec Change Log

- **Loop 1 (review of attempt 1, 2026-12-04).** Trigger: `@sidebar_drag` meant "the last press was in a sidebar": nothing cleared it on release, so after a sidebar click a press in a copy-mode pane (vmConfig's binding, no clear) and a drag there ran OUT and the copy silently failed; drags leaving over the status line or a keyboard tab switch left the ghost stuck and the clock frozen; a press racing a frame stayed unarmed and was never dropped; a release batched with a note was placed on rows never drawn. Amended: Code Map (tmux defaults, vmConfig bindings), Tasks (turn order, mark, vmConfig, tests, README, lit header text), one AC, Design Notes (the mark's full life cycle, end on `out` or hidden only). Known-bad state avoided: a mark that outlives its drag and swallows copies or resizes; a held drag no event can end. KEEP: everything else in attempt 1 was verified (51 unit tests, tab-drag 18/18) and stays: `src/ghost.rs` (Spot, place, screen, reverse), `src/drag/tab.rs` (drop, home), the `frame.rs` + `turn.rs` split of main.rs, input.rs motion parsing, `?1002h`, `Screen.tree`, `head::lit` + `tree::colour(tint, layer)`, the `Drag` struct, `Tab.index` removed, the ghost tests, tabrail-tab-drag-test's tmux wrapper logging control input and its copy of vmConfig's mouse config. Its full diff: `/tmp/claude-1002/-home-lde-Dev-tabrail-build/57fbd577-971b-4733-a5af-fa141ac65208/scratchpad/story2-attempt1.diff`; `git apply` it first, then change only what this entry amends.
- **Loop 2 (review of attempt 2, 2026-12-04).** Trigger: the drag still had no reliable end. tmux 3.8 reports no move over another pane, so a flick past the 1-column border never ran OUT; a release right after leaving unset the mark before the sidebar read `out`; a drag started on a second click (`SecondClick1Pane`) was never marked, so over the border it resized every sidebar's shared width; a tab hidden with a move pending kept its drag; a double click left a press with no release and froze the clock; vmConfig's releases re-copied a kept selection after a sidebar drag; a spot from an earlier frame could point at a row gone since. Amended: Code Map (shown.rs, SecondClick, no moves over panes, vmConfig copies), Tasks (hidden from the view, tick only while a ghost shows, grabbed row, stale spot, lit header fully dark, the new tests, README), one AC, Design Notes (`out` latched until the next press, set by any release outside; SecondClick marked; no pass-on or copy of a sidebar drag's release). Known-bad state avoided: a drag that ended outside and left no `out` for the sidebar to read. KEEP: attempt 2 is otherwise verified (54 unit tests, tab-drag 28/28, tree-drag 21/21): the turn order (release on the frame last drawn), the end on `out` or hidden, no armed flag, `tabrail-mouse.tmux` split from tabrail.tmux, its tmux 3.8 default reproductions, the `-mark` test file and its checks, `order.rs`, the README text. Its diff: `/tmp/claude-1002/-home-lde-Dev-tabrail-build/57fbd577-971b-4733-a5af-fa141ac65208/scratchpad/story2-attempt2.diff` (`git apply` first); vmConfig's commit 898a13a stays on `lde/sidebar-drag-mark`, change it with a new commit there.
- **Loop 3 (review of attempt 3, 2026-12-04).** Trigger: the mark still had holes a drag could fall through, each leaving the known-bad held drag: a third click replaces `MouseDown1…` (probed), so a drag started on it was unmarked and resized the sidebar over the border; a release whose SGR carries modifier bits is dropped by input.rs, so no event ever ended the drag; a release on a `…1Control*` location runs no binding. Also: when the dragged tab's own row left the frame no ghost was drawn, yet the release still applied the stale spot. Amended: Code Map (the probed click order), Design Notes (one end rule: any frame whose mark is not `1`, or hidden), Tasks (TripleClick marked, the grabbed row gone ends the drag, the new tests, README). Known-bad state avoided: a held drag with no event left to end it. KEEP: attempt 3 is verified (56 unit tests, tab-drag 35/35, tree-drag 21/21, shown 17/17) and stays whole: the `out` latch and its suppression of copy and resize, SecondClick marked, the release acted on the frame last drawn, the tick paused only while a ghost shows, hidden read from the view's state (keeping `tabrail-shown-test`'s clicked-while-seeming-hidden case), `@tabrail_out`, `head::lit` darkening every foreground, the grabbed-row and stale-spot rules already in, `tabrail-tab-drag-test-mark`, vmConfig's two commits. Its diff: `/tmp/claude-1002/-home-lde-Dev-tabrail-build/57fbd577-971b-4733-a5af-fa141ac65208/scratchpad/story2-attempt3.diff`; build on the working tree as it stands, which already holds it.

## Review Triage Log

| # | Source | Finding | Verdict | Route | Evidence |
|---|--------|---------|---------|-------|----------|
| 1 | verification-gap (other), edge-case, blind | Stale `@sidebar_drag` after a sidebar click: a press in a copy-mode pane (vmConfig's copy-mode-vi binding) does not clear it, the next drag runs OUT, the copy silently fails | high | bad_spec | tabrail.tmux sets it on press, nothing clears it on release; tmux-mouse.conf:18 handles that press; root MouseDrag1Pane tests `@sidebar_drag` truthy. Panes stay in copy mode after every mouse copy. |
| 2 | verification-gap | No test: after a sidebar click a content-pane drag copies and a border drag resizes | high | bad_spec | Pre-verified gap; the regression test for #1, folded into its fix. |
| 3 | verification-gap (other), blind, edge-case | Drag left over the status line, Empty/scrollbar, or a tab switched by key mid-drag: ghost stuck, clock and timers frozen | medium | bad_spec | tmux 3.8 has no MouseDrag1Status binding (list-keys); turn.rs waits without timeout while a drag is held. |
| 4 | blind, edge-case | Press racing a frame: `armed` from a `display` older than the press, the drag never dropped | medium | bad_spec | Tmux::ask queues clicks arriving during list-panes; they are handled with that turn's frame. |
| 5 | edge-case (claim) | "A drag ending outside changes nothing and leaves no ghost" not true for unarmed presses, status line, tab switch | medium | bad_spec | Same cause as #3 and #4. |
| 6 | edge-case | Release batched with a note: spot recomputed on a fresh frame the user never saw | low | bad_spec | turn.rs asks a frame before acting on a non-motion batch; fixed by acting on the frame last drawn (Design Notes). |
| 7 | verification-gap, blind | Release-time `ghost::place` tested only through a copy in the test helper; no release on another row than the last move | low | patch | Pre-verified; test added to the amended Tasks. |
| 8 | blind | Reorder within one group, the most common drag, untested | low | patch | No test drags a tab within its own group; added to Tasks. |
| 9 | blind | Lit header text about 1.2:1 on Köniz's lit band | medium | bad_spec | `head::lit` keeps bold #cdd6f4 on a band with a channel ≥ 200; spec fixed only the band. |
| 10 | blind | README says `tabrail-tmux restart` after a rebuild; the new bindings need tmux.conf re-sourced | low | patch | README:185; folded into the README task. |
| 11 | blind | README: group drags leaving the sidebar now end with nothing too | low | patch | tabrail.tmux marks every sidebar press; folded into the README task. |
| 12 | blind | Shell test sources vmConfig's mouse config with `copy-command 'xsel -ip'`: a failing run can write the user's X selection | medium | patch | tmux-mouse.conf:7; folded into the test task (override copy-command). |
| 13 | edge-case | A hand-written Default line duplicates Default's rows: the spot can be After(src), `move-window -a -s src -t src` | low | patch | groups::read keeps a Default line and appends Default; one guard (`id != src`), in the ghost task. |
| 14 | edge-case | Ghost into a group whose name `clean()` changes sets `@group` to a name no group has | low | defer | Pre-existing: the old drop_on used `clean(&group)` the same way. |
| 15 | blind | tmux 3.8 drag findings not in AGENTS.md pitfalls; `@sidebar_drag` listed without its values | low | defer | Fix edits AGENTS.md. |
| 16 | blind | `ghost::screen` returns unused rows; ghost computed twice per motion turn; Loop fields set from main.rs; `timer::parse` widened | false | reject | No named harm; refactor only. |
| 17 | blind | Shell test: leave-and-return, reader-bar border, "Zug gone" label, hard-coded line 10 | low | reject | Test hygiene with no defect; the status-line case is #3. |
| 18 | blind | input.rs button-32 parsing and `head::lit` lack unit tests | low | reject | Both exercised end to end by tab-drag-test's ghost checks. |
| 19 | edge-case (claim) | AC3: tmux gets commands between press and release | false | reject | Only tmux notes trigger a frame ask, which AC1 requires; motion-only turns send nothing (50-move check). |
| 20 | verification-gap, blind, edge-case | A drag out skipping the border, or let go right after leaving: no `out` ever read, ghost stuck, clock frozen | high | bad_spec | tabrail-mouse.tmux comment: tmux 3.8 reports no move over another pane; releases outside run `$NO`; turn.rs ends only on `out`. |
| 21 | blind | A drag started on a second click is never marked: over the border it resizes the shared width, the ghost never ends | high | bad_spec | Second press within the double-click time fires SecondClick1Pane, unbound; MouseDrag1Border then takes `resize-pane -M`. |
| 22 | edge-case | Tab hidden while a move is pending keeps the drag and its ghost | medium | bad_spec | shown.rs:39 returns once clicks are pending, also hidden; turn.rs drops only on `wake != Shown`. |
| 23 | blind | A double click on a sidebar row leaves a press with no release: no 1 s tick, the clock freezes | medium | bad_spec | turn.rs waits without timeout whenever `drag` is Some; DoubleClick1Pane passes a press on. |
| 24 | blind, edge-case | vmConfig's release bindings re-copy a kept selection after a sidebar drag | medium | bad_spec | tmux-mouse.conf:14-17 copy-pipe-no-clear runs whatever the mark; pre-existing, but the amended release rule owns these lines. |
| 25 | edge-case, blind | A spot kept from an earlier frame whose row is gone: no ghost drawn, yet the release moves the tab there | low | patch | ghost.rs `spot.or(d.spot.take())` never re-checks; folded into the ghost task. |
| 26 | edge-case | Tab drawn twice (hand-written Default line) grabbed on its second row: the first copy's line is removed | low | patch | ghost.rs:29 `position` finds the first; folded into the ghost task. |
| 27 | blind | Lit header: time, ▷ and + keep their colours, 1.8-2.1:1 on the lit band | low | patch | head::lit replaces only fg text; folded into the ghost task. |
| 28 | blind | README covers only configs binding after tabrail.tmux and omits drag and second-click keys | low | patch | tabrail-mouse.tmux now binds 45 keys; folded into the README task. |
| 29 | verification-gap, blind | vmConfig commit unpushed while load-bearing | low | patch | Process: pushed, PR'd and merged with the tabrail push at the end of the build. |
| 30 | verification-gap, blind | Release-first turn order has no test; turn.rs untestable without a pure step function | low | defer | A note batched with a release cannot be staged from the shell test; refactor out of scope. |
| 31 | blind | A group header dragged away and back still folds, toggles or opens + | low | defer | Pre-existing (`from == click.row`); story 3 owns group drags and CAP-5 for groups. |
| 32 | edge-case | Left, came back, let go inside before `out` was read: the drop applies | false | reject | The drag ended inside; CAP-5 covers drags ending outside. |
| 33 | edge-case | Right-click while a ghost shows opens the plain list's menu | low | reject | Needs both buttons held; fix adds state. |
| 34 | edge-case | Back-home check passes vacuously if `y` finds no row | low | reject | `y` finds the row in every run; hygiene only. |
| 35 | blind | Double click leaves the mark set, nothing unsets it | false | reject | Probed on a throwaway server: `MouseUp1Pane` fires after `SecondClick1Pane`, so `$NO` runs. A double click moving the keyboard into the sidebar (`select-pane`) is pre-existing and vmConfig's own binding. |
| 36 | blind, my probe | A drag started by a third click is unmarked: over the border it resizes the shared width and the ghost never ends | medium | bad_spec | `TripleClick1Pane` replaces `MouseDown1Pane` on the third press (probed); nothing binds it. |
| 37 | blind | A release carrying modifier bits is dropped by input.rs: nothing ends the drag, clock frozen | medium | bad_spec | input.rs keeps buttons 0, 2, 32 only; the release reached tmux, so `$NO` ran and no `out` was written. |
| 38 | edge-case (claim) | A release on a `…1Control*` location runs no OUT: the mark stays 1 and the drag is held | low | bad_spec | Same class as 36 and 37; control ranges need `pane-border-status on`, off in the user's config. Fixed free by the one end rule. |
| 39 | blind, verification-gap, edge-case | The dragged tab's own row gone from a newer frame: no ghost, yet the release applies the stale spot | medium | patch | `ghost::place` bails on `position(grabbed)?`; `turn.rs` discards that None and `drag.rs` still takes the `at.is_some()` arm. |
| 40 | verification-gap | The ghost's reverse video is pinned only before the first `\x1b[7m`; dropping the inner-reset `replace` passes every test | low | patch | ghost.rs `reverse()`; one byte-level assertion closes it. |
| 41 | verification-gap | Every release check runs with vmConfig's mouse config sourced, so tabrail's own release bindings are shadowed and untested | medium | patch | tabrail-tab-drag-test:18 sources the copy after tabrail.tmux; a server without it is a few lines. |
| 42 | blind | The `-mark` double click asserts only the tick, not the mark or a following copy | low | patch | tabrail-tab-drag-test-mark:60; folded into the test task. |
| 43 | blind | No unit test that a motion must not replace the stored press | low | patch | drag.rs:44 `if click.motion` is one line in front of the press branch; every unit Click hardcodes `motion: false`. |
| 44 | blind | Redundant `..` in `Drag { row, col, what, at, spot, .. }` swallows any field added later | low | patch | drag.rs:160; a direct deletion. |
| 45 | blind | `press()` in tabrail-tab-drag-test shadows tabrail-test-lib's with another signature, breaking the lib's `click`/`dblclick` there | low | patch | Rename it; a direct correction, and the `-mark` file now needs the lib's helpers. |
| 46 | blind, verification-gap | README: the paused clock is undocumented; the Files table points at the wrong tests for `drag/tab.rs`, `turn.rs`, `frame.rs` | low | patch | Folded into the README task. |
| 47 | blind, edge-case | Two group lines of one name: the ghost takes the first line's tint and lead, `head::lit` then finds no band and leaves the header unlit | low | reject | Group names are the key everywhere (`@group`, folds, timers), so duplicates are already ambiguous app-wide; no new harm from this story. |
| 48 | blind | `draw::screen` resizes `lines` to the pane height but not `rows`, so a click past the end can act on a row off screen | low | defer | Pre-existing in draw.rs; `ghost::place` guards its own path. |
| 49 | verification-gap | tmux 3.8 defaults tabrail newly took over (status, scrollbar, Empty) have no check | low | defer | Reviewer compared each against the tmux 3.8 binary; the user runs `status off` and no scrollbars. |
| 50 | blind | `tab::drop` allocates a Vec to take first/last and re-checks what `home` settled | false | reject | Refactor, no named harm. |
| 51 | blind | A modifier held during the moves freezes the ghost (modified motion dropped) while the masked release still moves `at`: the tab lands where no ghost stood | medium | patch | input.rs masks bits off releases only; turn.rs calls `d.to(click.row)` on the release. Mask motion too and ghost and drop agree again. |
| 52 | blind, edge-case | `ghost::gone` scans the untruncated `f.screen.rows` while `place` uses a clamped copy: with content taller than the pane the drag lives on with no ghost and the release applies a stale spot | low | patch | ghost.rs:28 clamps, :48 does not; reopens row 39 on that path. |
| 53 | blind | Clearing the mark sends no redraw signal, so "ends on any mark but 1" waits for a frame that need not be asked; `-plain` hid it by sending the refresh buffer itself | medium | patch | `$NO` is a bare `set -gu`; turn.rs waits without timeout while a ghost shows. `$NO` must signal `sidebar-refresh` when the mark was set, in tabrail-mouse.tmux and in vmConfig's release bindings. |
| 54 | blind, edge-case | tmux 3.8 does bind modified drag keys (`C-MouseDrag1Pane`, `C-MouseDrag1Empty`, `M-MouseDrag1Pane`, `M-MouseDrag1Border`, `C-MouseDown1Status`): Ctrl or Alt mid-drag hands the moves to tmux's own overlay and no OUT runs | medium | patch | Read from the tmux 3.8 binary's default table. The comments in tabrail-mouse.tmux and input.rs claiming no modified key is bound are wrong for drags; only the release half holds. |
| 55 | edge-case, verification-gap (other), blind (other) | A modified release outside the sidebar runs no binding and never reaches the sidebar: mark stays `1`, ghost stuck, clock frozen; AC5 still fails for it | medium | patch | tmux binds no modified release key at all, so binding `S-/M-/C-` `MouseUp1…`/`MouseDragEnd1…` to the same branches closes the class; input.rs's mask then only backs it up. |
| 56 | blind | `turn.rs` drains every queued click onto the pre-release frame, so a press arriving after that release records `what`/`row` from rows the drop just invalidated | medium | patch | turn.rs:42-44 gates on "any release" then `mem::take`s all clicks; handle them up to and including the release and leave the rest. |
| 57 | verification-gap, blind | `ghost::gone`'s rule is unverified where it runs: the only test re-implements turn.rs's condition, and nothing removes the dragged tab's row mid-drag | medium | patch | home.rs computes `held` itself; replacing turn.rs's filter with `frame.held` alone keeps all 59 green. A `kill-window` of the dragged tab from the test's own tmux covers it end to end. |
| 58 | verification-gap | Group drags are now ended by the mark too, and no test drags a group out of the sidebar | low | patch | tree-drag-test never leaves the sidebar; the drag-out half alone is worth pinning. |
| 59 | mine (verification run) | `tabrail-tree-drag-test`'s first group drag fails about 1 run in 5: `reset()` rewrites the groups file and signals a refresh, then drags at once, while a release is now applied to the frame last drawn | low | patch | Reproduced once in five runs under load. The behaviour is intended (act on what was shown); the test must wait until the sidebar has drawn the reset state before pressing. |
| 60 | blind | `src/drag/tests/moves.rs` asserts only that `row`/`col`/`what` survive, never that the moves left `at` and `spot` alone, and presses only a group row | low | patch | The tab arm is the one whose release forks on `at`. |
| 61 | blind | `tabrail-tab-drag-test-plain` uses `panes()`, defined in its sibling `-mark`, so the sourcing order is load-bearing and silent | low | patch | Move `panes()` beside `mark()` in the main file. |
| 62 | blind | `frame.rs`'s header indices are untestable and an off-by-one silently disables every drag | low | patch | `held` reads `h.get(5)` while `width::keep` takes `h.get(6..)`; a cheap assertion on `FORMAT`'s field count keeps them in step. |
| 63 | blind | README's rebuild paragraph runs to 127 columns and leaves the `tabrail-chat` sentence stranded in the mouse prose | low | patch | README.md:202; the file wraps at ~103. |
| 64 | verification-gap, edge-case (claim) | vmConfig's own `TripleClick1Pane` shadows tabrail's and sets no mark, so in the user's real config a third-click drag still resizes every sidebar; `-plain` hides it by re-sourcing tabrail's bindings | low | defer | Confirmed: vmConfig sources after tabrail.tmux. The fix needs that line changed there, which breaks `tabrail-slot-test`'s guard because it is context in spec-reader-bar's 5- and 6-vmconfig.patch, a second spec's fixtures. Needs a triple click then a drag over the border; costs a resized sidebar. |
| 65 | edge-case | The mark is global, so a left press in another session would end a drag in flight in the first | low | reject | One pointer cannot be held down in one session and pressed in another; no other event runs `$NO`. Keying the mark per client adds state for an unreachable case. |
| 66 | blind | AGENTS.md still says a build needs only `tabrail-tmux restart`, and names only tabrail.tmux as what tmux.conf loads | low | defer | Fix edits an agent-context file. |

