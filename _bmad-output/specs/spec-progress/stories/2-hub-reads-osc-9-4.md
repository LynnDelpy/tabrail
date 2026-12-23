---
title: 'The hub reads OSC 9;4 from pane output'
type: 'feature'
created: '2026-12-19'
status: 'done'
baseline_commit: '89734701556463047a249f19dc1ae048d51b4ddf'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-progress/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Programs that report progress with OSC 9;4 (pacman wrappers, curl wrappers, systemd tools) are not seen by tabrail: tmux drops the sequence and the hub attaches with `no-output` (GitHub issue #95).

**Approach:** The hub, the one control client, reads the sequence from `%output` and sets the same `@progress` option story 1's helper sets. A measurement comes first and gates the story.

## Boundaries & Constraints

**Always:**
- Step 1, measure on a throwaway server (`tabrail-test-lib`), one at a time, write the numbers in the story's notes: the hub's CPU (utime+stime over 60 s) and PSS with `no-output`, and with output on for every pane, at 75 tabs idle; with eight panes streaming a few KB/s (Claude-like); with one pane flooding (`yes`). Budget: hub idle CPU within +0.05 points and PSS within +1 MiB of the tree without it at 75 idle tabs; the sidebars' redraw age does not grow while a pane floods for a minute. If the budget breaks and the narrower variant of SPEC.md open question 2 (panes whose command is no shell) does not hold it either: stop, report to the orchestrator, ship nothing.
- Then, if it holds: the hub drops `no-output` (or keeps it and turns panes on with `refresh-client -A %N:on` for the panes it watches: whichever the measurement shows is cheaper; `tmux -V` here is 3.8, say what the flags do there); `%output %PANE DATA` (and `%extended-output` if flow control is on) is decoded (octal escapes `\ooo`), scanned per pane by a small state machine for `ESC ] 9 ; 4 ; STATE [; PERCENT] (BEL | ESC \)`, across chunk boundaries and two sequences in one chunk; another OSC, a malformed one or one longer than 64 bytes is ignored without stopping the scan; panes whose `pane_current_command` is `claude` are not watched (Claude Code sends OSC 9;4 itself while it thinks: its row shows its state); a pane the hub does not know is ignored.
- The hub sets `@progress` (`set -p -t %N @progress 'STATE;PERCENT;EPOCH'`, state 0 `-u`) through its own connection, once per change of state or of percent in steps of one point and at most twice a second per pane; sidebars read it as in story 1. A flooding pane is rate-guarded: more than 1 MiB/s for 2 seconds switches it off with `refresh-client -A %N:off`, one quiet second switches it on again; no `%output` byte is ever written to a file or a log.
- `src/hub/out.rs` is the reader (`%output` today is a notification passed on as text): keep files under 100 lines (a new `src/hub/osc.rs` for the scanner with unit tests: chunk splits, BEL and ST, 0 clears, a 100-byte garbage OSC, claude excluded, percent clamped to 100); a tmux test (`test/tabrail-osc-test`) printing sequences in a work pane and reading the sidebar's row; `tabrail-hub-test` and the dashboard tests still green; perf at 75 tabs in the PR with both numbers. README (which programs, the hub's reading, the flood guard), AGENTS.md (the hub no longer only `no-output`; the exception and why), CHANGELOG line and `Check:` bullet (`printf '\e]9;4;1;57\a'` in a tab: 57% on its row, `printf '\e]9;4;0\a'` clears).

**Never:** a second control client, a pipe-pane per pane, writing pane output anywhere, watching `claude` panes, a change to what the sidebars display.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Set | `printf '\e]9;4;1;57\a'` | `@progress` `1;57;EPOCH` within a second | N/A |
| Split | the sequence split over two `%output` lines | the same | N/A |
| Clear | `\e]9;4;0\a` | option unset | N/A |
| Other OSC | `\e]0;title\a`, `\e]9;4;7\a` | nothing set | N/A |
| Flood | `yes` for a minute | pane switched off and on, sidebars not stalled | N/A |
| Claude | `claude` in the pane | not watched | N/A |

</frozen-after-approval>

## Code Map

- `src/hub.rs` (:34 the attach with `-f ignore-size,no-output`; `State` in `src/hub/state.rs` writes to tmux), `src/hub/out.rs` (the reader), `src/control.rs` (`Event`), `test/tabrail-hub-test`, `tabrail-perf-test` and `tabrail-perf-test-mem` (the PSS counts), `README.md:579` (resurrect and the hub client), `AGENTS.md` (`no-output` in the pitfalls). Story 1 of spec-restore renames the client's argv[0]: merged before this one starts.

## Tasks & Acceptance

**Execution:**
- [x] the measurement -- numbers in the story's notes (gate)
- [x] `src/hub/osc.rs` (+ tests), `src/hub/out.rs`, `src/hub.rs`, `src/hub/state.rs` -- scan, rate guard, set the option
- [x] `test/tabrail-osc-test`; perf run; README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a pane that prints OSC 9;4 sequences, when the hub runs, then its row shows and clears them as the helper's does, `claude` panes excluded.
- Given the perf test at 75 tabs, then the hub's cost is inside the budget, or the story reports and ships nothing.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-osc-test`, `tabrail-hub-test`, `tabrail-progress-test`, `tabrail-perf-test 5 75`, `tabrail-perf-test-mem-test`, then every `test/*-test`, one at a time -- expected: no FAIL.

## Implementation Notes

- **The measurement (the gate, first):** a one-off script (not in the repo; `tabrail-perf-test` has no phase with output on) on a throwaway server built as `tabrail-perf-test` builds one, 75 tabs, tmux 3.8, 120 s to settle, then 60 s per phase: idle; eight panes each printing 3000 random bytes as base64 once a second (Claude-like, about 4 KB/s each); one pane running `yes` with 10 tab switches in it (3 s after it started). CPU is `schedstat` of every thread of the hub, of its tmux client and of the tmux server, as a share of one core; PSS from `smaps_rollup`; bytes read from the hub's `rchar`. Order head, base, base, head, one at a time, her groups file's hash unchanged. Head is the final code, base the release tip 8973470 (`no-output`):

  | | base (two runs) | head (two runs) |
  |---|---|---|
  | hub CPU idle / idle again after the flood | 0.019, 0.019 / 0.020, 0.021 % | 0.020, 0.020 / 0.020, 0.020 % |
  | hub CPU, eight panes streaming (read by the hub) | 0.018, 0.019 % (10 KB/s) | 0.038, 0.038 % (46 KB/s) |
  | hub CPU, a flood (read by the hub) | 0.029, 0.028 % (13 KB/s) | 0.069, 0.068 % (169, 172 KB/s: the phase starts 3 s after the flood, so it holds only the start of the burst at the first wait's end) |
  | hub + client PSS idle (MiB) | 1.47+0.67, 1.47+0.69 | 1.65+0.66, 1.63+0.68 |
  | hub + client PSS after the flood (MiB) | 1.52+0.67, 1.51+0.69 | 1.77+0.66, 1.77+0.68 |
  | tmux server CPU idle / streaming | 0.65, 0.67 / 1.43, 1.43 % | 0.69, 0.69 / 1.70, 1.68 % |
  | switch median / max in the flood (ms; the 10 switches end before the first wait is over) | 36 / 41, 34 / 42 | 35 / 39, 36 / 42 |

  The tmux client's CPU is 0 in every phase (tmux hands its stdin and stdout descriptors to the server, which writes the output into the hub's pipe: the cost is the server's, 0.3 points while eight panes stream, and the hub's). Measured on 2fed033; the final code differs from it in comments only. Gate: idle CPU +0.001 points (limit 0.05), PSS +0.16 MiB idle and +0.25 after a flood (limit 1): **inside.** `tabrail-perf-test 5 75` on 6690b2d (the final code) against the base, head, base, base, head, base, head, head, base: switch median 27, 27, 32, 28 ms head against 27, 27, 28, 32 base, max 39, 31, 47, 37 against 37, 38, 41, 47, reader 36 to 43 against 36 to 40, hook 10.6 to 11.5 against 10.6 to 13.4 (one slow run on each side); her groups hash unchanged around each.
- **What tmux 3.8 does (probed on a throwaway server, a control client over a socket pair):** `no-output` wins over `refresh-client -A '%N:on'` (accepted, nothing arrives), so the hub drops it; without it every pane's output arrives as `%output %N DATA` (bytes under 32 and `\` as `\ooo`, bytes from 0x80 raw, so not always UTF-8); `%extended-output` only comes with `pause-after`, which is never on, so it is not handled; `refresh-client -A '%N:off'` works per pane when `no-output` is not set, and a pane switched on again delivers only what comes after; pane ids must be quoted (`'%12'`) in a control command. An `if` whose condition holds is answered with two `%begin/%end` blocks, which would shift every reply the hub's sidebars wait for: the hub's own commands are followed by `display-message -p tabrail-sync` and every reply up to that marker is the hub's.
- **The flood, the real cost:** tmux queues a control client's notifications and replies *behind* the output it holds for it. A pane running `yes` reaches the hub at some 13 MB/s (100+ MB/s is produced), so every sidebar's redraw waits: without a guard a tab switch took 10 s. The guard switches the pane off after 2 hot seconds (over 1 MiB/s); it is switched on again when its window has had no output for a second (asked of tmux in the command itself, `window_activity`, once a second) or when its wait is up. A pane switched on while it still floods costs one switch of about a second (some 23 MB read by the hub in 2 s) and is off again. The first build had a fixed wait of a minute, so a long flood stalled the sidebars every 62 s; the spec owner asked for a back-off.
- **The back-off (`pane.rs`):** the wait is 60 s, and twice as long (up to 5 min, the spec owner's cap) for a pane that is flooding again within 10 s of the end of a wait; any other flood starts at 60 again. A wait's end counts for the first flood after it only: a quiet check can switch the pane on in between, which the hub does not see (a unit test failed with 240 for 60 before this). The state is the pane's entry in the reader's table; a pane id is checked as `%N`, ids rise per tmux server and the hub dies with its server, and the 10 s bound means nothing of a closed pane's wait can reach another. `TABRAIL_FLOOD_WAIT` (2 to 60 s) shortens the first wait for a test.
- **The stalls measured (`yes` for 450 s on 2fed033, 20 tabs, real time, wait 60 s):** in a hidden tab, switching tabs every 2 s: switches of over 200 ms at 1.0, 62.9, 184.8 and 426.5 s (1.00, 1.11, 1.22, 1.02 s), 428 others 14 to 50 ms; the gaps between are 62, 122 and 242 s (1x, 2x, 4x). In the shown tab, timing how long a rename of another tab takes to show in its sidebar: 1.5, 62.6, 185.3 and 427.2 s (0.50, 1.33, 0.69, 0.87 s), 291 others 5 to 24 ms. After Ctrl+C a report written every 5 s was set within 7 s in both, so **a window where nothing writes is read again within seconds, the shown tab too**. A shown sidebar does keep its window busy while a row counts seconds (a Claude or a command in its first minute, `status.rs`): with one such row the report was set 62 s after Ctrl+C, when that row turned to minutes. With many Claude sessions such a row is often there, so in the shown tab the loss is likely, not rare, and bounded by the wait. With the first wait shortened to 6 s: a pane that floods for 60 s and then prints a line every 0.5 s was read 42 s after the flood (the rest of its 48 s wait), and leaving the tab did not help.
- **The change:** `src/hub/osc.rs` (the scanner: BEL and ST, across `%output` lines, another OSC and a malformed one skipped, over 64 bytes skipped, percent at most 100), `flood.rs` (the guard), `pane.rs` (what a pane has set, at most twice a second, the last report of a burst kept, a clear never lost, the same report again after a minute), `watch.rs` and `watch/waits.rs` (the panes, the commands and the pauses), `out.rs` (the reader now reads bytes, scans `%output` where it reads it and never queues, forwards or writes it), `side.rs` (the former `tmux_side`), `state.rs` (the `tabrail-sync` marker after the hub's own commands), `hub.rs` (no `no-output`). A pane is acted on through one command, `if -F -t '%N' '#{!=:#{pane_current_command},claude}' "set -p -t '%N' @progress 'S;P;EPOCH'"` (`set -pu` for a clear). Tests: 15 checks in `test/tabrail-osc-test` and unit tests in `osc/tests.rs`, `flood/tests.rs`, `watch/tests.rs`, `watch/tests/holds.rs`, `watch/tests/backoff.rs`, `watch/floods.rs`, `out/tests.rs`, `state/tests.rs`, `state/tests/own.rs`; `test/tabrail-hub-continuum-test` expects the hub client's `-f ignore-size`.
- **Where the frozen text is silent or differs, and what was built:** (1) "one quiet second" is a `window_activity` check once a second, which is the *window's* (the pane's own later output, a split tab's other panes and, in the shown tab, a sidebar row that counts seconds); the shell test floods a hidden tab. (2) `claude` panes are scanned and not acted on: the exclusion is in the same `if` that sets and unsets, because the hub cannot know a pane's command at the moment of the output, and a pane that starts `claude` later must be left alone as well. (3) The flood guard counts the bytes as tmux sends them, the escapes included. (4) "Once per change of state or of percent in steps of one point and at most twice a second": a report inside the half second is held and the last one is set at its end, so the final value of a burst is never lost, and a clear of nothing is dropped except the first one of a pane (the hub cannot know that nothing is set before it has set or unset). (5) The percent a report leaves out is the last one the program reported (0 after a clear). (6) The `tabrail-sync` marker, above. (7) "Pane switched off and on, sidebars not stalled" holds except for one switch of about a second when a flood starts and at each wait's end (1, 3 and 7 minutes into an endless flood, then every 5).
- **Limits, documented:** an endless flood still costs a switch of about a second at each wait's end; after a flood a window that keeps writing (a sidebar row counting seconds in the shown tab included) keeps the pane off until a second without output or the wait's end (at most 5 min), and its reports are lost meanwhile; a flood with pauses of a second or more is switched on at each pause by the quiet check and pays the first stall again (the back-off does not touch it); no budget over several panes (ten panes at 900 KB/s each trip nothing: tmux's `pause-after`, untried, would bound the lag for them: the follow-up if that matters); a program that reports once and then works silently loses its mark after 5 minutes (the spec's assumption, as for the helper); a program that sends OSC 9;4 under `tabrail-progress run` fights it for the option; late output more than 3 s after an `off` ends the quiet checks (it could be a backlog tail; the guard fires again after two hot seconds); the shell tests cannot prove a pane's output is never written to a file beyond the token check (one token, the test's folder and the hub's runtime folder, and the hub's open files).
- **Not done:** the mutation check. The harness (a script that changes one line in a copy of the tree and runs the tests for it, 36 mutants drafted) was refused twice by the auto-mode classifier and is not worked around: the three reviewers' verification-gap pass stands in for it, and the spec owner may run mutants of their own. A unit test of the hub (`hub::state::tests::a_sidebar_that_cannot_be_written_to_is_dropped`) failed twice in parallel `cargo test` runs of the work tree and not once in 300 runs alone nor in 24 full runs on the base or on this branch: not reproduced, not a change of this story (it is in `state.rs`, whose tests the story only split into two files).
- **Verification:** `cargo test` 459 + 7, five times in a row on 2fed033 with tmux out of its environment; `test/tabrail-osc-test` 15 ok; the 52 `test/*-test` one at a time on 6690b2d with her groups hash `d42e44bd9c47` unchanged around each, every one rc 0 without a FAIL (51 ran; `tabrail-panes-menu-test` skips itself until vmConfig's pane-menu PR is merged); `tabrail-perf-test 5 75` and the measurements above.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap) on the diff without `_bmad-output`, one round.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a held report (a clear too) is stranded when another report went out between the wait's start and its wake (blind, edge, gap: medium) | medium | patch | `Wait::Set` waits out the rest of the half second again; unit test with the sequence 0, 100, 520, 560 ms |
| the 2000-pane clear forgets a pane that is off, so nothing switches it on (edge, blind, gap: medium) | medium | patch | closed panes only are dropped (`retain` off, held or waiting); unit test with 2010 panes |
| the claude exclusion covered the set and not the clear, and the hub believed it had set what tmux skipped (blind, edge, gap: medium) | medium | patch | the clear has the same `if -F`; README says claude panes are scanned and not acted on, not "not watched" |
| the kept percent: a clear did not forget it, a held report's percent was lost to the next one without (blind, edge, gap: medium) | medium | patch | `pct` is the last reported percent, 0 after a clear; unit tests for both |
| `set: None` meant "unset" and "unknown": after a hub restart a clear was dropped (edge, blind: low-medium) | low | patch | `sure`: the first clear of a pane is always sent; unit test |
| no test that the sidebars' replies are not taken for the hub's own, with a real `if` (gap, blind: medium) | medium | patch | `tabrail-osc-test`: a client of the hub's socket sends 100 commands while reports run, each must get exactly its own reply; state tests for an error reply and for two replies |
| the flood chain pinned only by shape: the second before now, the 60 checks, the guard working (gap: medium) | medium | patch | unit tests (`window_activity` before epoch-1, check 59 asks, 60 switches on, the table), and `rchar` of the hub over the switches in a flood in the shell test (37 KiB, a flood that is on is 13 MB/s) |
| the minute's repeat not pinned with a new stamp (gap: low-medium) | low | patch | the epoch is an argument; the test reads the stamp at 60 and 61 s |
| a failed thread spawn left `waiting` set for good or a pane off (edge, gap, blind: low) | low | patch | `Watch::abandon`, unit test |
| the scanner's state survived a pane being off (edge: low) | low | patch | reset when output shows the pane on again, unit test |
| `window_activity` is the window's: in the tab shown the sidebar's own redraws (a ticking time) keep a flooding pane off until the minute (blind, edge: medium) | medium | document | README, AGENTS; the test floods a hidden tab, as the one that can be asserted; measured on the back-off build: true while a row counts seconds, not for a quiet sidebar, see the last row |
| late output after the off ends the checks, though it could be a backlog tail (edge, blind: low) | low | document | tmux's backlog was 0.5 s in the measurement and the guard fires again every two hot seconds; a comment names it |
| the chain asks on after the pane came on, up to 60 times a flood (edge, blind: low) | low | reject | two short commands a second for a minute at most, after a flood |
| no aggregate budget over the panes, escaped bytes counted, tmux's `pause-after` untried (blind, edge: medium design) | medium | document | README and AGENTS name them; `pause-after` bounds the lag and is the follow-up if ten panes at 900 KB/s turn out to matter |
| README and AGENTS: the files table lacked two test files, the `@progress` bullet said nothing writes it, placeholders unquoted, `state.rs` at 101 lines (blind: low) | low | patch | all four |
| the shell test's `hubpid` could match its own grep, `hop` counted in a subshell, an unbounded loop, a locale-dependent range, one calm sample (blind, gap: low) | low | patch | `pgrep -f` as `tabrail-hub-test` does, `$RANDOM`, bounded, `LC_ALL`, the slowest of three |
| nothing pins that no output byte reaches a file (gap: low) | low | patch | a token in a pane's output is in no file of the test's folder or the hub's runtime folder, the hub holds no file but its lock |
| the reader: a line over its buffer, `%output` text inside the attach block, a reply with raw bytes (gap: low) | low | patch | three unit tests in `out/tests.rs` |
| `tabrail-progress run -- CMD` around a program that sends OSC 9;4 itself: the two fight (edge: low) | low | document | one line in the README |
| a program that reports once and then works silently loses its mark at 5 minutes (blind: low) | low | document | the spec's assumption, as for the helper; the README claim reworded |
| the cost has no test in the repo (gap, blind: low-medium) | low | document | measured by a one-off script (numbers in the notes); the README says so |
| a long OSC ended by ST on the `over` path (gap: low) | low | patch | unit test |
| the mutation check was not run: the auto-mode classifier denied the harness twice | note | skip | the three reviewers' verification-gap pass stands in for it; the spec owner may run its own mutants |
| `watch.rs` (121 lines) and `watch/tests.rs` (110) over the file rule after the fixes (own) | low | patch | split: `watch/waits.rs`, `watch/tests/holds.rs`; no change of behaviour (`cargo test` and the shell suite on the split tree) |
| `hub::state::tests::a_sidebar_that_cannot_be_written_to_is_dropped` failed in parallel runs (own, then asked by the spec owner) | low | patch | a `cat` another test forks holds a copy of the closed socket end until it execs, so the write to it still goes through: 11 of 300 runs of `hub::` on the branch, 1 of 300 on the base (fewer tests fork there), 0 of 300 single-threaded; the test notes again until the peer is dropped: 0 of 1000 |
| the one-minute fallback switches a pane that still floods on again: a stall of about a second every 62 s (advisor, then measured: high) | high | patch | first documented; the spec owner asked for the back-off in this story (60 s doubled up to 5 min), built with unit tests and measured (above) |
| a quiet switch-on within 10 s of a wait's end still doubled the next wait (advisor: medium) | medium | patch | the wait's end counts for one flood; unit test, failing before (240 for 60) |
| "a shown tab's sidebar keeps the window busy, so a pane there stays off until its wait is up" (first build's notes and README; measured on the back-off build) | medium | patch | true while a row counts seconds (62 s after Ctrl+C with one), false for a quiet sidebar (7 s); README, AGENTS, the `CAP` comment and these notes say which |

## `off` replaced by `pause`

Found by the spec owner after the back-off build (tmux 3.8, no tabrail): a pane that every client has turned `off` is no longer read by tmux (`man tmux`, `refresh-client -A`), so the program blocks on its write. With no terminal attached the hub is the only client; the base never turned a pane off. Their probe: 38 writes in 4 s with the pane on, 0 with `off`, 38 again with a second control client; with `pause` 38 and no `%output`, `continue` resumes, `on` does not lift a pause.

The guard now pauses (`refresh-client -A %N:pause`) and continues (`:continue`) on all three paths (quiet check, the wait's end, a wait that could not start). tmux's `%pause` and `%continue` lines are dropped in the reader (`out.rs`): `route.rs` would pass them to every shown sidebar. If tmux writes them inside the reply block of the command that caused them (not checked yet), they are part of the hub's own reply, which is discarded anyway. The checks still end by the `BACKLOG` rule or the wait, not by `%continue`. Test: `test/tabrail-osc-detached-test` (no terminal attached: a flooding program's counter keeps advancing), committed before the fix.

**Measured with `pause` (5dbab59):** the new test is red on the commit before the fix (030206e: the program's counter stuck at 715) and 4 ok on the head. The spec owner, with real sidebars and hub, no terminal attached, one pane writing some 1.8 MiB/s: base 8973470 1.79 MiB/s (longest standstill 0.2 s), 8e57a6f (`off`) 0.98 (2.1 s), with a second writing pane in the window 0.09 MiB/s and 60.2 s standstill; 5dbab59 1.77 in both cases, 0.2 s. A terminal client on any session keeps tmux reading, so it was the no-terminal case only. Stalls, `yes` for 200 s, 20 tabs: hidden tab 1.00, 1.20, 1.36 s at 1.0, 62.8, 184.7 s, 188 other switches 14 to 31 ms; shown tab 0.50, 1.28, 0.58 s at 1.5, 62.7, 185.5 s, 128 others 6 to 26 ms; in both the report was set 7 s after Ctrl+C. Tests on 5dbab59: `cargo test` 460 + 7, `tabrail-osc-detached-test` 4, `tabrail-osc-test` 15, `tabrail-hub-test` 11, `tabrail-hub-continuum-test` 7; the whole suite on 8e57a6f by the spec owner (51, rc 0).

**What this leaves stale above:** the 450 s stall times, the flood rows of the measurement table and the 62 s read-again with a ticking row were measured with `off` and stand for that build only.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `off` blocks the flooding program when no terminal is attached (spec owner: high) | high | patch | `pause`/`continue`; a failing test first |
