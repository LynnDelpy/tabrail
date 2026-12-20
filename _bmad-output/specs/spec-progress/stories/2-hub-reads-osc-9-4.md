---
title: 'The hub reads OSC 9;4 from pane output'
type: 'feature'
created: '2026-12-19'
status: 'in-progress'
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
- [ ] the measurement -- numbers in the story's notes (gate)
- [ ] `src/hub/osc.rs` (+ tests), `src/hub/out.rs`, `src/hub.rs`, `src/hub/state.rs` -- scan, rate guard, set the option
- [ ] `test/tabrail-osc-test`; perf run; README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a pane that prints OSC 9;4 sequences, when the hub runs, then its row shows and clears them as the helper's does, `claude` panes excluded.
- Given the perf test at 75 tabs, then the hub's cost is inside the budget, or the story reports and ships nothing.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-osc-test`, `tabrail-hub-test`, `tabrail-progress-test`, `tabrail-perf-test 5 75`, `tabrail-perf-test-mem-test`, then every `test/*-test`, one at a time -- expected: no FAIL.
