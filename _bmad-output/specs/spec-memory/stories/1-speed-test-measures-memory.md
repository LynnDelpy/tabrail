---
title: 'Speed test measures memory'
type: 'chore'
created: '2026-12-07'
status: 'done'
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

**Approach:** Per tab count, after the switch passes, the same line also prints the sidebars' history lines, the inner server's RSS growth over the passes, the PSS of everything tabrail runs for that server apart from the todo corners, its control-mode clients, and the corners' PSS on its own. Record the baseline at 5 and 75 tabs before any other story of this spec lands.

## Boundaries & Constraints

**Always:**
- The existing fields keep their names, order and meaning; the new ones come after them: `hist=<lines>` (sum of `history_size` over sidebar panes), `grow=<MiB>` (server VmRSS after both passes minus before the first), `pss=<MiB>` (PSS from `/proc/PID/smaps_rollup` of every process tabrail runs for the inner server except the todo corners: its panes' processes and their children for sidebars, slots and the reader, and any tabrail process outside panes, such as a shared connection later), `ctl=<n>` (control-mode clients of the inner server), `corner=<MiB>` (PSS of the corner processes of that server: its `@corner` panes' processes and their children, and any `tabrail-corner` process outside panes, such as the watcher).
- Only the throwaway servers' processes count, never the user's (`tabrail-pt`, `$T`).
- Leaves no server, process or file behind; Ctrl-C and TERM as today.

**Never:** Touch the default socket; run alongside another tabrail test; change what a pass does (the switch medians stay comparable with spec-performance's).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Today's code | `tabrail-perf-test 5 75` | `hist` above 0, `ctl` equal to the tab count, `pss` and `corner` in MiB, each above 0 and disjoint | N/A |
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
- [x] `tabrail-perf-test` -- RSS before the first pass, the five fields appended to the line; header comment lists them.
- [x] `README.md` -- Files table row; the Fast bullet's numbers stay until stories change them.
- [x] this story's Implementation Notes -- baseline of `tabrail-perf-test 5 75` on c9bb1d7 before anything else.

**Acceptance Criteria:**
- Given main at c9bb1d7, when `tabrail-perf-test 5 75` runs, then it exits 0 with two lines carrying all old fields plus `hist`, `grow`, `pss`, `ctl`, `corner`, and `tmux -L tabrail-pt ls` fails afterwards.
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

- Two more runs, so the later stories know what a difference has to beat. The first is the one
  above, the second the same build, the third this story's final code (the review patches: the
  narrowed `TMUX` match and `closure(held, 1)`):

| tabs | field | run 1 | run 2 | run 3 | spread |
|---|---|---|---|---|---|
| 5 | switch / reader / hook ms | 9 / 80 / 9.4 | 9 / 84 / 10.4 | 10 / 96 / 11.1 | 11 / 20 / 18% |
| 5 | hist / grow / pss / ctl | 1483 / 0.4 / 12.3 / 5 | 1522 / 0.5 / 12.3 / 5 | 1483 / 0.5 / 12.3 / 5 | 3 / - / 0 / 0% |
| 75 | switch / reader / hook ms | 30 / 120 / 12.2 | 33 / 133 / 12.8 | 41 / 154 / 15.2 | 37 / 28 / 25% |
| 75 | max / switch@hooks ms | 46 / 25 | 63 / 26 | 57 / 30 | 37 / 20% |
| 75 | hist / grow / pss / ctl | 1698 / 2.2 / 164.1 / 75 | 1695 / 2.3 / 164.3 / 75 | 1699 / 2.2 / 164.2 / 75 | 0.2 / - / 0.1 / 0% |

- So the two kinds of field are not read the same way. `pss`, `ctl` and `hist` repeat to within 0.2%
  at 75 tabs, and a story may rest a claim about them on a single run. The medians move by up to 37%
  between runs of one build on an idle-looking machine, so a speed claim needs either a gap well
  over that or several runs; the 75-tab switch alone spans 30 to 41 ms here, which is most of the
  distance CAP-5 asks spec-performance to close. `grow` is 0.4-0.5 MiB at 5 tabs and 2.2-2.3 at 75,
  steady enough to compare but only to one decimal.
- The run above is run 1. Taking any single run as the baseline would flatter or punish the later
  stories by a third, which is why all three are here.
- The split, after the user's amendment, `./tabrail-perf-test 5 75` on this story's final code,
  exit 0, no server left:

```
tabs=5  switch=24ms max=62ms  switch@hooks=17ms hooks=9.7/s reader=162ms idle=0.08% hook=38.9ms hist=1483 grow=0.4MiB pss=6.1MiB  ctl=5  corner=7.0MiB
tabs=75 switch=61ms max=108ms switch@hooks=54ms hooks=9.6/s reader=223ms idle=4.75% hook=15.4ms hist=1699 grow=2.3MiB pss=79.6MiB ctl=75 corner=85.4MiB
```

- Read the memory fields of that run and ignore its speed: the machine carried a load average of 8.4
  (two of the user's own `fabaclaude` processes at ~83% of a core each, two python at 55-62%) where
  the three runs above had 0.5-0.6. The test said so itself on stderr, `tabs=75: idle halves 8.80%
  and 0.70% are over 25% apart`, and a 5-tab hook call of 38.9 ms against the 75-tab one of 15.4 ms
  is the load, not the tabs. So the speed baseline stays the median of the three clean runs above,
  and a later story's run does not count as a sample while that warning is on it.
- The memory fields held up even so: `hist` 1699 and `grow` 2.3 MiB are exactly the clean runs'
  figures, and `pss` 79.6 plus `corner` 85.4 is 165.0 MiB against the 164.1-164.3 the single field
  measured, 0.5% apart. The corners are 52% of what the old single field counted, which is the
  proportion story 6 and story 7 are judged on; neither target turns on a tenth of a MiB (story 6
  moves `pss` from 79.6 to 30, story 7 `corner` from 85.4 to 25).
- At 5 tabs the split is 6.1 + 7.0 MiB, so a corner costs a tab about what everything else tabrail
  runs for it costs together, which is CAP-8's case in one line.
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
  2.2 MiB over the two passes at 75 tabs. The second pass runs only while `HOOK` is executable, so
  with no hook `grow` and `hist` span the one pass a count then makes, and such a line is not
  comparable with a full run's.
- `pss` and `corner` sum `Pss:` from `/proc/PID/smaps_rollup` over one walk of `/proc`, split by
  `pset`: the tabs' own panes' descendants and the test's own (`$$`, which its hook calls hang under)
  are marked out first, then the `@corner` panes' descendants, then the sidebar, reader and slot
  panes' descendants and every other process whose `TMUX` names that socket *and* that server pid
  (`-L tabrail-pt` is reused by every tab count, so the pid keeps a leftover of the count before out;
  the corner watcher carries session `-1` there but the same pid, so it stays in). Of those outside
  the panes, the ones whose command line names `tabrail-corner` go to `corner`, the rest to `pss`:
  a pane is told by its mark, never by a name, so dropping `@corner` from either filter moves the
  corners into `pss` instead of hiding them. The two sets are disjoint and their union is what the
  single field counted: at 3 tabs `pss=3.7MiB` and `corner=4.0MiB` against the one `pss=7.7MiB` of
  the run before the amendment.
  Checked by dumping the counted set at 3 tabs: in `pss` 3 sidebars, their 3 `tmux -C attach-session`,
  2 slots with their `tabrail-slot` sleeps and the reader's `sleep 99999`; in `corner` 3
  `tabrail-corner run` and 1 `tabrail-corner watch` (today's only tabrail process outside a pane);
  the 3 tabs' own zsh and the test's own processes in neither.
- `ctl` counts `#{client_control_mode}` over `list-clients`, so the outer server's attach is not in it.
- The baseline block above was measured before the user's amendment, when one `pss` held both sets:
  its `pss=164.1MiB` at 75 tabs is today's `pss` plus `corner`. The amended fields' own baseline is
  the coordinator's to record.
- The reader `pss` counts here is the lib's `cd / && exec sleep 99999`, not the live reader's
  `claude -p`, which cost-today.md puts at 141 MiB on its own: `pss` is what tabrail's own processes
  cost on a throwaway server, not the live footprint, and CAP-3's saving will not show in it.
- The inner server's absolute RSS is in no field: it is read twice and only the delta is reported.
  The frozen Boundaries name exactly four fields, so a fifth would deviate; the server is also in
  none of them, since its `TMUX` is empty and it is no pane's descendant.
- Verification: the run above; `SETTLE=5 IDLE=2 HOOK=/nonexistent ./tabrail-perf-test 3` gives
  `tabs=3 ... hook=n/a hist=743 grow=0.3MiB pss=7.7MiB ctl=3` and its `ok` line, exit 0, nothing on
  stderr, no server left, and `3 4` in one run gives a line and an `ok` per count. The committed
  `tabrail-perf-test-mem-test` (14 checks, exit 0) holds the matrix's third row (a pid gone before
  the read counts 0, nothing on stderr, no server needed), the counted set itself and its split:
  dropping `#{@corner}` from the `@corner` filter or from the `theirs` one, dropping the
  `tabrail-corner` name rule, dropping `closure(held, 1)` (which a job planted with `run-shell`
  stands in for, as a shared connection will) or dropping `closure(theirs, 0)` each make it FAIL,
  which no run of the speed test could. A helper with a syntax error now makes the test exit 2 with
  a word on stderr before a server starts. `bash -n` and `shellcheck -x` on the three files leave
  only the classes the repo's own tests carry (SC2016, SC2034, SC2154, SC2155, SC2015). The test
  stays at 99 lines, the helper is 71 and its test 86.
- An apostrophe in the awk comment `# the tabs' own panes` closed the program's single quote, so the
  helper did not parse and the test could not source it; it was a comment-only edit made after a
  green run, which is why no run caught it. AGENTS.md has the pitfall.

## Spec Change Log

- 2026-12-10, the frozen block amended by the user, not by this build: `pss` now excludes the todo
  corners and a fifth field `corner` counts them, after `ctl`. Triggered by the baseline this story
  recorded: 164.2 MiB at 75 tabs against the 55.5 MiB of cost-today.md, because spec-todo-list's
  corners came after this spec was written and the field counted every process tabrail runs. The
  user's decision is in PR #62 (`lde/spec-memory-corners`, SPEC.md CAP-4 keeping 30 MiB, new CAP-8
  giving the corners 25 MiB, and cost-today.md's corner section), and story 7 now owns the corners'
  cost. The same PR makes this story's variance finding a SPEC constraint: a speed claim is the median
  of three runs.
  Known-bad state avoided: one figure mixing 86 MiB of corner bash with 78 MiB of sidebars, control
  clients, slots and the reader, against a 30 MiB target that was written for the second group alone,
  which would have made story 6 unpassable while hiding the larger cost.
  KEEP: the `theirs` filter still excludes `@corner`, or the corners are marked as a tab's own panes
  and leave both fields; `pset` and the corner set stay disjoint and their union is what the single
  field counted before; the test's mutation checks (`#{@corner}`, `closure(held, 1)`,
  `closure(theirs, 0)`) keep failing the build when the partition changes.

## Review Triage Log

Layers: BH blind-hunter (10 findings, one with four parts), EC edge-case-hunter (7), VG
verification-gap (2 gaps plus 4 other findings). No intent_gap and no bad_spec, so no loopback;
`review_loop_iteration` stays 0. Several layers found the same defect; the rows below keep one per
claim and name the group. The quoting break that made the helper unsourceable was found and fixed
before the review, by `bash -n` on the two files.

| # | Finding | Verdict | Route | Evidence |
|---|---|---|---|---|
| VG1 | Nothing asserts the four fields are in the line and the script always `exit 0`, so the `./tabrail-*-test` sweep that stories 2 and 6 run cannot fail on it | high | patch | Stories 2 and 6 both say "every `tabrail-*-test`, one at a time … no FAIL"; `./tabrail-perf-test` matches that glob and ends `exit 0`, while every other suite ends `exit $((fails > 0))`. The layer reproduced the already-shipped break: the fields vanish and the exit stays 0 |
| EC6 | `source "$R/tabrail-perf-test-mem"` is unchecked, so a broken helper costs a 9-minute run that prints no fields and exits 0 | high | patch | Exactly what happened on this branch at f16c6fd. `bash -n` on the test does not catch it, because `source` is a runtime operation |
| VG2, BH8, VG-O3 | No committed test runs `hist`, `rss`, `pss`, `ctl` or `mem`, so a change to the counted-process set is invisible | high | patch | `grep -rln perf-test-mem` finds only the test itself. Dropping `#{@corner}` from the two filters leaves all 75 corner processes out of `pss`, prints a plausible figure, says nothing on stderr and exits 0. The one-off harnesses (the 3-tab dump, the stubbed-`t` matrix run) are committed nowhere, and nothing in the repo runs `bash -n` |
| BH1, EC1, VG-O1 | `grow` prints a fabricated signed MiB when either RSS read is empty, instead of the file's `n/a` | medium | patch | `${1:-0}`/`${r:-0}` at `tabrail-perf-test-mem:49`. Driven directly: `mem 1024` with the server gone prints `grow=-1.0MiB`. The file's own convention for an unavailable measurement is `hook=n/a`, `switch@hooks=n/a`, `rate=n/a` |
| BH6, EC4 | The `held` pids are marked without their descendants, while `mine` gets the full walk | low | patch | `tabrail-perf-test-mem:35-36` marks `h[i]` alone. The one inhabitant today already forks: `tabrail-corner-run`'s `watch` calls `tmux display` and `ensure`. `closure(held, 1)` is one line instead of two and makes the sets symmetric |
| EC3 | `TMUX=$s,` matches any process holding that socket path, and the socket name is reused by every tab count, so a leftover from the previous pass's server would be counted | low | patch | `tabrail-perf-test-mem:18`; `-L tabrail-pt` is fixed and `t kill-server; settle 1` ends each count. Narrowing it to the server pid is one line, but the pattern must stay wide enough for the processes that have to remain in `held`, which the fix verifies on a throwaway server first |
| BH10d | The header comment was rewrapped from ≤105 to 110-120 columns, so all eight lines read as changed for two sentences of new content | low | patch | Measured: the old header's longest line is 105, the new one 120; `tabrail-perf-test-mem` 103, `tabrail-test-lib` 101, `tabrail-corner-test` 102, `tabrail-slot-test` 104. CLAUDE.md asks for surrounding style and no uninvited refactoring |
| BH5 | `grow` and `hist` are promised "over the passes" but span one pass when `HOOK` is missing, and nothing says so | low | patch | The second pass runs only inside `[[ -x $HOOK && -n $sock ]]` at `tabrail-perf-test:86-93`, so the notes' own `HOOK=/nonexistent` line is not comparable with a full run |
| BH3 | The baseline's `pss` counts the lib's `sleep 99999` as the reader, not the live `claude -p`, and nothing says so | low | patch | `tabrail-test-lib:58` sets `@tabrail_reader 'cd / && exec sleep 99999'`; `cost-today.md:12` puts the live reader at 141 MiB, close to the whole 75-tab `pss`. A caveat in the notes, no code change |
| BH9 | The new AGENTS.md pitfall sits under "tmux pitfalls" with no tmux in it, and its `bash -n` clause does not say on which file | low | patch (sentence), defer (section) | The list already carries non-tmux traps (`LINES`, `pgrep -f`, `stty`, `send-keys -l`), so the placement is consistent and moving it is deferred as an agent-context edit. Naming the helper in the clause this change itself introduced is a three-word correction, not a rewrite of agent instructions |
| BH2 | The inner server's absolute RSS is read twice and never reported; the line carries only the delta | low | patch (caveat) | True: `pss` cannot include the server (its environ carries no `TMUX`, and it is no pane's descendant). A fifth field would deviate from the frozen Boundaries, which name exactly four, so the notes record that the absolute figure is deliberately absent |
| BH4, EC5 | `hist=0`, `ctl=0` and `pss=0.0` are both the success signal and the silent-failure signal | medium | patch (as VG1) | Real, and the root cause is VG1's missing assertion. A `check` on the line catches a dead server loudly; an extra field or an `n/a` branch per field is more complexity for a case the assertion already covers |
| EC2 | `hist` and `ctl` do not redirect tmux's stderr, so a dead server writes "no server running" there | low | rejected | The bad outcome is real but the fix points the wrong way: that line on stderr is the only thing today that reveals a broken measurement, and the AC's "nothing on stderr" holds on a good run. Silencing it would hide what VG1's assertion is being added to catch |
| BH7 | `pss` greps `/proc/[0-9]*/environ` across every process on the machine to find three or four pids | low | rejected | Real, and harmless here: only filenames are printed, EACCES is swallowed, and ~700 small reads cost nothing once per tab count. The proposed third `closure` seeded from `$spid` changes which processes count (the server's own `run-shell` jobs join the set) for no measured gain, so it adds risk, not safety |
| BH10b | The README row names `grow` among the helper's parts though the functions are `hist`, `rss`, `pss`, `ctl` and `mem` | false | rejected | The row opens "The memory fields of `tabrail-perf-test`, sourced by it", so it is describing the four fields, where `grow` belongs and `mem` does not. "VmRSS over the passes" and "RSS growth" are the same statement |
| BH10a, EC7 | The frontmatter `baseline_commit` and AC 1 say c9bb1d7 while the notes record 49e4d6c | low | rejected, surfaced | Real and documented at length in the notes. Both fixes edit this build's spec, which triage rejects, and the AC is the human's to change. Raised with the user instead: `baseline_commit` is also the workflow's own field, so the spec author's perf-baseline value collides with it |
| BH10c | The Code Map still says `tabrail-perf-test` is 98 lines and does not list the new file | low | rejected | True (99 now). The fix edits this build's spec |
| VG-O2 | `hist` covers `@sidebar` panes only, while story 2 changes slots and `tabrail-chat` too | medium | defer | Correct, and story 1's frozen field definition is explicitly "sum of `history_size` over sidebar panes". It makes story 2's first AC thin: its slots have a second AC, but the reader runs the lib's `sleep` in this test, so chat's history is unobservable here. Not this story's defect |

Every patch above is in the tree. Verification after them, run one test at a time: a helper with a
syntax error appended makes `./tabrail-perf-test 3` exit 2 with its word on stderr before any server
starts, and the helper was restored byte for byte; `./tabrail-perf-test-mem-test` 11 ok, exit 0,
twice; `./tabrail-perf-test 5 75` exit 0 in 9 min 14 s, both lines plus an `ok` per count, nothing on
stderr, `tmux -L tabrail-pt ls` failing afterwards; `SETTLE=5 IDLE=2 HOOK=/nonexistent
./tabrail-perf-test 3` exit 0 with `hook=n/a` and the four fields. No tmux server, process or
runtime file of either test left behind.
