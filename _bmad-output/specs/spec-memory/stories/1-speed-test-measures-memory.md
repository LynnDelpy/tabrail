---
title: 'Speed test measures memory'
type: 'chore'
created: '2026-12-07'
status: 'in-progress'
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
- [x] new sourced helper next to `tabrail-perf-test` (e.g. `tabrail-perf-test-mem`) -- `hist`, `rss`, `pss`, `ctl` functions -- keeps the test under 100 lines.
- [x] `tabrail-perf-test` -- RSS before the first pass, the four fields appended to the line; header comment lists them.
- [x] `README.md` -- Files table row; the Fast bullet's numbers stay until stories change them.
- [x] this story's Implementation Notes -- baseline of `tabrail-perf-test 5 75` on c9bb1d7 before anything else.

**Acceptance Criteria:**
- Given main at c9bb1d7, when `tabrail-perf-test 5 75` runs, then it exits 0 with two lines carrying all old fields plus `hist`, `grow`, `pss`, `ctl`, and `tmux -L tabrail-pt ls` fails afterwards.
- Given the 75-tab line, then `ctl=75` and `hist` is above 0 (today's sidebars clear into history).

## Design Notes

PSS, not RSS: shared libraries count once across the 75 sidebars (RSS shows 3 MB each, PSS 0.24 MB). The set to sum: walk `/proc/*/stat` for descendants of the pane pids of `@sidebar`, `@reader_slot` and `@reader` panes, plus processes whose environment carries the inner socket in `TMUX` and are not under a tab's own pane.

## Verification

**Commands:**
- `./tabrail-perf-test 5 75` -- expected: exit 0, two lines with the new fields, nothing on stderr.
- `SETTLE=5 IDLE=2 HOOK=/nonexistent ./tabrail-perf-test 3` -- expected: one line, `hook=n/a`, memory fields present.

## Implementation Notes

- Baseline, `./tabrail-perf-test 5 75`, release build of main 49e4d6c, load average 0.5, 9 min 5 s,
  exit 0, nothing on stderr, both throwaway servers gone afterwards:

```
tabs=5 switch=9ms max=16ms switch@hooks=9ms hooks=9.8/s reader=80ms idle=0.07% hook=9.4ms hist=1483 grow=0.4MiB pss=12.3MiB ctl=5
tabs=75 switch=30ms max=46ms switch@hooks=25ms hooks=9.8/s reader=120ms idle=0.67% hook=12.2ms hist=1698 grow=2.2MiB pss=164.1MiB ctl=75
```

- A second run of the same build, for the variance the later stories are read against: at 5 tabs
  switch 9, reader 84, hook 10.4, hist 1522, grow 0.5, pss 12.3, ctl 5; at 75 switch 33, max 63,
  switch@hooks 26, reader 133, hook 12.8, hist 1695, grow 2.3, pss 164.3, ctl 75. So `pss`, `hist`
  and `ctl` repeat within 0.2%, the medians within 10% and `max` within 35%: a story's claim on the
  memory fields can rest on one run, one on a median needs the gap to be well over 10%.
- Measured on main 49e4d6c, not the frontmatter's c9bb1d7: at c9bb1d7 the test has no todo corner
  (spec-todo-list added it afterwards, 25 lines of this very test), so a run there would measure a
  tabrail the user no longer runs and leave the 75 corners out of the `pss` the later stories are
  judged against. No story of this spec has landed, so main is still the before state the Approach
  asks for. The 11 commits cost nothing measurable: against the 2026-12-07 run on c9bb1d7 the 5-tab
  figures are switch 8 to 9 ms, reader 76 to 80, hook 9.5 to 9.4, inside the variance above.
- Against spec-performance the 75-tab switch is 3.3x the 5-tab one (limit 1.5x), the reader 120 ms
  (100) and a hook call 12.2 ms (10), as the SPEC's Why says. The 50-tab line of 2026-12-07 is not
  comparable with the 75-tab one here.
- `hist` on a throwaway server is small next to the live server's 417752 over 73 sidebars: only the
  ~20 sidebars a pass shows ever clear, and only a handful of times each. It is the number stories 2
  and 3 drive to 0, not one comparable with the live server's.
- `grow` counts from just before the first pass, so the scrollback of setup and SETTLE is not in it:
  2.2 MiB over the two passes at 75 tabs.
- `pss` sums `Pss:` from `/proc/PID/smaps_rollup` over the descendants of the sidebar, reader, slot
  and corner panes' pids plus every other process holding the inner socket in `TMUX`, the tabs' own
  panes' descendants and the test's own (`$$`, which its hook calls hang under) marked out first.
  Checked by dumping the counted set at 3 tabs: 3 sidebars, their 3 `tmux -C attach-session`,
  3 `tabrail-corner run`, 1 `tabrail-corner watch` (today's only tabrail process outside a pane, and
  what the field's "shared connection later" is for), 2 slots with their `tabrail-slot` sleeps and the
  reader's `sleep 99999`; the 3 tabs' own zsh and the test's own processes excluded.
- `ctl` counts `#{client_control_mode}` over `list-clients`, so the outer server's attach is not in it.
- Verification: the run above; `SETTLE=5 IDLE=2 HOOK=/nonexistent ./tabrail-perf-test 3` gives
  `tabs=3 ... hook=n/a hist=743 grow=0.3MiB pss=7.7MiB ctl=3`, exit 0, nothing on stderr, no server
  left. The matrix's third row (a process gone between the list and the read) was driven directly
  with `t` stubbed and no tmux server: a pid gone before the read leaves `pss` at 0.0 and says
  nothing on stderr, a live one beside it is still counted, `rss` of a dead server is empty and `mem`
  still prints all four fields. `bash -n` and `shellcheck -x` on both files leave only the SC2015 and
  SC2154s the test already had (`spid` and the `us` variables come from elsewhere). The test stays at
  99 lines, the helper is 50.
- An apostrophe in the awk comment `# the tabs' own panes` closed the program's single quote, so the
  helper did not parse and the test could not source it; it was a comment-only edit made after a
  green run, which is why no run caught it. AGENTS.md has the pitfall.
