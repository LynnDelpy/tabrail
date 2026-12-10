---
title: 'One tmux connection per session'
type: 'refactor'
created: '2026-12-07'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-memory/cost-today.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Every sidebar holds its own `tmux -C attach-session`: 73 control clients (38 MiB PSS) beside 73 sidebars (17.5 MiB), and every tmux notification wakes all 146 processes. That makes a 50-tab switch 2.5× the 5-tab one and a Claude hook call 11.2 ms against 9.5 (SPEC CAP-4, CAP-5).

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
| 75 tabs | `tabrail-perf-test 5 75` | `ctl=1`, `pss` at most 30 MiB, switch at most 1.5× the 5-tab one, hook at most 10 ms | N/A |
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
- Given three runs of `tabrail-perf-test 5 75`, none of them warning about idle halves on stderr, then every 75-tab line shows `ctl=1` and `pss` at most 30 MiB (the todo corners are counted in `corner`, not in `pss`: story 1, CAP-4), and across the three the median switch median (also `switch@hooks`) is at most 1.5× the 5-tab one, `hook` at most 10 ms and reader at most 50 ms.
- Given every `test/tabrail-*-test`, run one at a time, then all pass.

## Design Notes

The notes a hidden sidebar needs carry its session or window id (`%session-window-changed $S @W`, `%layout-change @W`, `%client-session-changed`, `%client-detached`), so routing needs no tmux query. Today's `%begin … 1` / `%end` pairing per command keeps working if the connection process tags each forwarded command with its sidebar and answers in tmux's order. Resurrect: a sidebar with no child process restores as a bare shell; a cheap named child (as `tabrail-slot` does with `exec -a`) costs ~0.12 MiB PSS per tab, inside the 30 MiB.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- every `./test/tabrail-*-test`, one at a time, then three `./test/tabrail-perf-test 5 75` -- expected: no FAIL; the 75-tab line as in the ACs.
