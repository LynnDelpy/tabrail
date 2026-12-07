---
title: 'Speed test measures memory'
type: 'chore'
created: '2026-12-07'
status: 'ready-for-dev'
baseline_commit: 'c9bb1d7b21963990218e6c762a6a2b0cd41f1bfb'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-memory/cost-today.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `tabrail-perf-test` measures time and CPU only, so none of this spec's memory work can be shown before and after, and it has only run at 5 and 50 tabs while the user runs 73 (SPEC CAP-7).

**Approach:** Per tab count, after the switch passes, the same line also prints the sidebars' history lines, the inner server's RSS growth over the passes, the PSS of everything tabrail runs for that server, and its control-mode clients. Record the baseline at 5 and 75 tabs before any other story of this spec lands.

## Boundaries & Constraints

**Always:**
- The existing fields keep their names, order and meaning; the new ones come after them: `hist=<lines>` (sum of `history_size` over sidebar panes), `grow=<MiB>` (server VmRSS after both passes minus before the first), `pss=<MiB>` (PSS from `/proc/PID/smaps_rollup` of every process tabrail runs for the inner server: its panes' processes and their children for sidebars, slots and the reader, and any tabrail process outside panes, such as a shared connection later), `ctl=<n>` (control-mode clients of the inner server).
- Only the throwaway servers' processes count, never the user's (`tabrail-pt`, `$T`).
- Leaves no server, process or file behind; Ctrl-C and TERM as today.

**Never:** Touch the default socket; run alongside another tabrail test; change what a pass does (the switch medians stay comparable with spec-performance's).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Today's code | `tabrail-perf-test 5 75` | `hist` above 0, `ctl` equal to the tab count, `pss` in MiB | N/A |
| No hook | `HOOK=/nonexistent` | memory fields still printed | N/A |
| A process gone between list and read | sidebar exits mid-read | it counts 0 | no error output |

</frozen-after-approval>

## Code Map

- `tabrail-perf-test` -- 98 lines: setup, `pass`, `idle`, `med`, the per-N loop and its line.
- `tabrail-test-lib` -- `t`, `o`, `inner`, `cleanup`, `rd`, `pids`; 67 lines.
- `README.md` -- Fast bullet quotes the perf numbers; Files table lists the test files.

## Tasks & Acceptance

**Execution:**
- [ ] new sourced helper next to `tabrail-perf-test` (e.g. `tabrail-perf-test-mem`) -- `hist`, `rss`, `pss`, `ctl` functions -- keeps the test under 100 lines.
- [ ] `tabrail-perf-test` -- RSS before the first pass, the four fields appended to the line; header comment lists them.
- [ ] `README.md` -- Files table row; the Fast bullet's numbers stay until stories change them.
- [ ] this story's Implementation Notes -- baseline of `tabrail-perf-test 5 75` on c9bb1d7 before anything else.

**Acceptance Criteria:**
- Given main at c9bb1d7, when `tabrail-perf-test 5 75` runs, then it exits 0 with two lines carrying all old fields plus `hist`, `grow`, `pss`, `ctl`, and `tmux -L tabrail-pt ls` fails afterwards.
- Given the 75-tab line, then `ctl=75` and `hist` is above 0 (today's sidebars clear into history).

## Design Notes

PSS, not RSS: shared libraries count once across the 75 sidebars (RSS shows 3 MB each, PSS 0.24 MB). The set to sum: walk `/proc/*/stat` for descendants of the pane pids of `@sidebar`, `@reader_slot` and `@reader` panes, plus processes whose environment carries the inner socket in `TMUX` and are not under a tab's own pane.

## Verification

**Commands:**
- `./tabrail-perf-test 5 75` -- expected: exit 0, two lines with the new fields, nothing on stderr.
- `SETTLE=5 IDLE=2 HOOK=/nonexistent ./tabrail-perf-test 3` -- expected: one line, `hook=n/a`, memory fields present.
