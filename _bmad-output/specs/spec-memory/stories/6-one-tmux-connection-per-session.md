---
title: 'One tmux connection per session'
type: 'refactor'
created: '2026-12-07'
status: 'done'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-memory/cost-today.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Every sidebar holds its own `tmux -C attach-session`: 73 control clients (38 MiB PSS) beside 73 sidebars (17.5 MiB), and every tmux notification wakes all 146 processes (SPEC CAP-4). The wake-ups were first blamed for the slow switch; the build showed they are not (story 8).

**Approach:** One process per tmux session holds the session's only tabrail control connection, sends the sidebars' commands over it and passes on each notification only to the sidebars that need it: everything to the shown one; to a hidden one only what `shown.rs` follows (its tab becoming current, terminals attaching, detaching or switching session, its own tab's layout change). Sidebars stay the panes' processes and draw as today.

## Boundaries & Constraints

**Always:**
- Behaviour exactly as today: drawing, clicks, menus, drags and ghosts, timers, widths, `tabrail-tmux refresh` (the `sidebar-refresh` buffer), shown/hidden rules of spec-performance story 2.
- Each sidebar's command gets its own reply, in order, as `Tmux::ask` does now; a command one sidebar sends never blocks another's reply for longer than tmux takes.
- Robust: the connection process starts on demand (the first sidebar of a session that finds none; one at a time, e.g. `flock`), ends when no sidebar is left, and if it dies or is killed every sidebar works again within 2 s. Files and sockets keyed by tmux server pid and session (pane ids repeat across servers).
- Resurrect save and restore brings every sidebar back (it saves a pane process's children; vmConfig matches `~attach-session -f ignore-size,no-output` and `~release/tabrail` today). If vmConfig `@resurrect-processes` must change: its own `lde/` branch, commit, push, merge.
- `tabrail-tmux restart` and old-binary sidebars during it: a mixed moment must not leave a tab without a working sidebar.

**Never:** Draw several sidebars from one process; a crate; a tmux call spawned per frame; test on the default socket or run two tabrail tests at once.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| 75 tabs | `tabrail-perf-test 5 75` | `ctl=1`, `pss` at most 52 MiB | N/A |
| Kill it | `kill` the connection process | sidebars draw and switch again within 2 s | a new one starts |
| Two sessions | sessions A and B | one connection each; each sidebar follows its own | N/A |
| Detach and attach | terminal detaches, attaches | hidden sidebars wake once, the shown one draws at once | N/A |
| Restore | resurrect save, kill-server, restore | every tab one working sidebar, no extra pane | N/A |
| Restart | `tabrail-tmux restart` | every sidebar respawned and working | N/A |

</frozen-after-approval>

## Code Map

- `src/control.rs` -- `Tmux`: spawns `tmux -C`, `ask` one command per line, `wait`, reader thread splitting replies (flag 1) and notes; 97 lines.
- `src/shown.rs` -- the notes a hidden sidebar follows and its `list-clients`; client names `client-PID` tell control clients from terminals.
- `src/turn.rs`, `src/frame.rs` -- the shown sidebar's turn and its `display` + `list-panes` per frame.
- `src/main.rs` -- start-up: `display` for ids, `Tmux::attach`, `set -p @sidebar 1`.
- `src/width.rs` -- a hidden sidebar's `display`/`resize-pane` on its tab's layout change.
- `test/tabrail-shown-test` -- which sidebars write per case; `test/tabrail-perf-test` -- `ctl`, `pss` (story 1).
- `tabrail-tmux` `restart`, `ensure`; vmConfig `tmux.conf:83` `@resurrect-processes`.

## Tasks & Acceptance

**Execution:**
- [ ] `src/` -- the per-session connection process (a mode of the `tabrail` binary or a second binary in `Cargo.toml`) and the sidebars' side of it behind today's `Tmux` interface; split files by job, none over 100 lines.
- [ ] resurrect -- verify save and restore on a throwaway server; adjust what a sidebar leaves for resurrect, or vmConfig, so restore works.
- [ ] tests -- the matrix; `test/tabrail-shown-test`'s cases still hold.
- [ ] `README.md` -- Fast bullet (one connection per session, the new numbers), Files table, `AGENTS.md` if a pitfall shows.

**Acceptance Criteria:**
- Given three runs of `tabrail-perf-test 5 75`, none of them warning about idle halves on stderr, then every 75-tab line shows `ctl=1` and `pss` at most 52 MiB (the todo corners are counted in `corner`, not in `pss`: story 1, CAP-4). Switch, hook and reader are story 8's, not this story's.
- Given every `test/tabrail-*-test`, run one at a time, then all pass.

## Design Notes

The notes a hidden sidebar needs carry its session or window id (`%session-window-changed $S @W`, `%layout-change @W`, `%client-session-changed`, `%client-detached`), so routing needs no tmux query. Today's `%begin … 1` / `%end` pairing per command keeps working if the connection process tags each forwarded command with its sidebar and answers in tmux's order. Resurrect: a sidebar with no child process restores as a bare shell; a cheap named child (as `tabrail-slot` does with `exec -a`) costs ~0.12 MiB PSS per tab, inside the 52 MiB.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- every `./test/tabrail-*-test`, one at a time, then three `./test/tabrail-perf-test 5 75` -- expected: no FAIL; the 75-tab line as in the ACs.

## Implementation Notes

- **The shape.** One `tabrail --hub SESSION SOCK` process per tmux session and build of the binary holds
  `tmux -C attach-session -f ignore-size,no-output`. A sidebar dials its socket (`link.rs`, `link/dial.rs`) and
  sends `H PANE WINDOW`, `S 1|0` (takes every notification, or the few of `route.rs`) and `C COMMAND`; the hub
  answers `r LINE`... `e` in the order tmux replies, notes as `n LINE`, `x` when tmux is gone. `Tmux` keeps
  its interface (`ask`, `wait`, `notes`, `clicks`), so `turn.rs`, `frame.rs`, `width.rs` and the drag code are
  untouched; `shown.rs` gained one line (it tells the hub when its tab is shown or hidden). Files are all
  under 100 lines: `hub.rs` 96, `hub/state.rs` 84, `hub/out.rs` 27, `link.rs` 78, `link/dial.rs` 78,
  `route.rs` 27, `control.rs` 86.
- **One command, one reply, in order.** `State.command` pushes the asker and writes the line under one lock;
  `reply` pops the oldest. A sidebar that left takes its reply with it and shifts nobody. 5 unit tests.
- **Hidden sidebars get three kinds of note** (`route.rs`, 5 unit tests): their tab becoming current, a layout
  change of their own tab, a terminal (name not `client-PID`) attaching, detaching or switching session. A
  mutant that gives them everything fails `tabrail-shown-test`'s "hook burst: hidden ones quiet".
- **Start on demand, end with the last sidebar.** A sidebar that finds no socket starts a hub with `setsid -f
  /proc/PID/exe --hub` every second it gets no answer (detached, or the pane closing would end it for the
  others; this build's image even if its file was replaced); a hub takes a file lock (`File::try_lock`, std
  since 1.89) beside its socket, and a second one ends at once. It ends three seconds after its last sidebar.
- **Lost hub: the sidebars dial again, and re-sync.** Each connection has a number; a command sent on an older
  one gets an empty reply when the new one is up, and `frame.rs` skips an empty frame. Notes went by
  meanwhile, so the link leaves a synthetic `%tabrail-lost` note and `shown.rs` asks the terminals again.
  Found by the hub test: a tab switched while the hub was gone left the old tab "current" for good.
- **The hub's own tmux client dying is not the session ending.** The advisor's review pointed out that
  `detach-client -a` or an OOM kill of that one process would have closed every sidebar (before this story it
  cost one). `tmux_side` now runs `has-session` and tells the sidebars `x` only if the session is gone;
  otherwise the hub ends alone and they dial a new one. Mutant (always `x`): the hub test fails three rows.
- **Resurrect.** A sidebar has no tmux client child any more, and resurrect saves a pane process's first
  child, so each sidebar starts a `sleep infinity` with the sidebar's own path as argv[0]. vmConfig's existing
  entry `~release/tabrail->...` matches it and types the sidebar back: **no vmConfig change**, and a restore
  works the moment she pulls. Verified on a real save, kill-server and restore (`tabrail-slot-test`, now with
  a check that every tab of the restored session has one `@sidebar` and exactly one pane more than before the
  save, the saved reader's, which comes back as a bare shell there because that test's reader command has
  no restore entry; plain main does the same, A/B on a worktree of `c76fc00`). A sidebar without the sleep
  gives four extra bare shells and fails that check. The `~attach-session -f ignore-size,no-output` entry
  matches nothing a sidebar runs now, but the save she has now still names it: it stays until a save has run
  on this build (README).
- **Security review of the socket.** An automated review flagged the socket directory: the fallback is a shared
  `/tmp/tabrail`, where another user could plant a directory and stand in for a hub. `dial.rs` now creates it
  `0700`, refuses one that is not a real directory of this user, and closes a loose one of ours; the socket is
  `0600`. `UnixStream::peer_cred` is still unstable in std, so a private directory is the access control, as
  it should have been for menu.rs, whose files share it.
- **Memory: the 30 MiB of the story was a mistake of the spec, not a build failure, and my first figure for
  the replacement was wrong too.** Sidebars (13.9 MiB cold) and slots (16.7) alone are 30.6, before the hub
  or any child. I measured 41.0 MiB at 75 tabs on a server nobody had switched through and gave that to
  Lynn, who took 42 as the bound. `tabrail-perf-test` prints **51.6 MiB** (all three runs, to the
  decimal; 78.6 before): its 40 switches show 40 sidebars first, 0.324 MiB per sidebar on average
  there against 0.185 on a server nobody switched through (the cause is not measured). By command, in the
  test's own process: sidebars 24.3, their `sleep` 8.4, slots 16.6, hub 1.6, its client 0.5, reader 0.1.
  Lynn then decided: the hub ships, the bound is **52 MiB** (#74), no rework of the children. A known way
  down that was not scheduled: 24.0 MiB by finding restored sidebars by their pane title after a restore and
  giving each slot one sleep instead of two (cold figures).
- **Tests that measured the old transport, and what they said.** `tabrail-shown-test` counted `wchar`, which
  does not count `sendto`, the socket write: a sidebar that asked tmux every second "wrote nothing"; strace
  showed it ticking. It now adds the context switches of all its threads. `tabrail-perf-test-mem-test`'s
  expected set learned the hub and its client. `tabrail-slot-test` and `-save` had two checks that looked
  once, after a fixed pause, for sleeps a hangup was still killing; `gone` now waits up to 10 s (a commit of
  its own). Each of these failed twice, alone, before it was understood.
- **The 6-run baseline of `tabrail-slot-test` on plain main** (c76fc00, one at a time, load at start 9.9, 10.1,
  8.2, 9.8, 12.2, 9.5): 5 passed; run 5 failed "kill-server: no sleep of any slot left", in the save phase,
  before any restore. That is the sampling race `gone` now closes. In four of the six runs the previous server
  was still dying when the next started (`server exited unexpectedly`), and that broke none.
- **Mixed builds, run once by hand** (not in the repo's tests: it needs main's build): a throwaway server on a
  fresh build of `c76fc00`, three sidebars with three control clients of their own; this branch's
  `tabrail-tmux restart` over it left three working sidebars and one control client (the hub's), a switch
  drew; then a new tab, whose sidebar main's own hook started next to the hub ones, gave four working
  sidebars and two clients, and all of them drew.
- Mutations, each reverted and compared with `cmp`: sidebar without its sleep (restore check fails), hub always
  saying `x` (three rows), hub passing hidden sidebars everything (shown test), and earlier the pre-existing
  checks of `tabrail-hub-test` on a missing re-sync.

## Measured

Three runs of `tabrail-perf-test 5 75` on this branch (off main: the reader fix of story 5 is not in it),
543, 560 and 543 s, exit 0, nothing on stderr, one-minute load at start 1.04, 1.30 and 4.02:

```
                5 tabs                                75 tabs
switch     9 / 10 / 8 ms                        33 / 41 / 30 ms
@hooks     9 / 12 / 8 ms                        26 / 36 / 21 ms
hook       9.5 / 14.3 / 9.9 ms                  10.8 / 16.7 / 11.0 ms
reader     89 / 109 / 88 ms                     141 / 159 / 141 ms
pss        5.0 / 5.0 / 4.9 MiB                  51.6 / 51.6 / 51.6 MiB
ctl        1 / 1 / 1                            1 / 1 / 1
```

- **Story 6's acceptance lines, `ctl=1` and `pss` at most 52 MiB, are met:** `ctl=1` (75 before), and
  `pss` 51.6 MiB against 78.6, down 27 MiB (34%).
- **What the Intent expected of the switch did not happen, and that is story 8's.** The Intent says 146
  processes waking on every notification is why a 75-tab switch is 2.5 times the 5-tab one. With them
  gone the 75-tab switch median is 33 ms against 9 at 5 tabs, 3.7 times, and under hook calls 26 against
  9; before this story the same instrument gave 30 to 41 ms at 75 tabs. So the premise did not hold. The
  hook call is 11.0 ms median against 12.2 to 15.2 before, and the reader 141 ms on this branch (story 5's
  fix, #72, brings it to 54). Where the 75-tab switch spends its time is not known: that is
  `8-where-the-switch-spends-its-time.md`, which starts from `cost-today.md`'s "After the hub" section,
  not from this story.
- Every test of the repo, one at a time: 24 of 26 passed at once, `tabrail-shown-test` and
  `tabrail-perf-test-mem-test` after the test fixes above, each green alone (the sweep, 26 tests at load 1 to
  12). After the rebase onto main (#72, #73, #74 merged) the four suites that touch the overlap, below.

## Left for Lynn

After pulling and building: `./tabrail-tmux restart` in `~/Dev/tabrail`. Each sidebar is respawned and the
first one starts the hub. Then, in her tmux: `tmux list-clients -F '#{client_control_mode}' | grep -c 1`
should print 1 (73 before), `pgrep -fc -- '--hub '` 1, and a resurrect save then restore (or
`prefix Ctrl-r` on a throwaway) should bring the sidebars back as before: vmConfig is unchanged.
