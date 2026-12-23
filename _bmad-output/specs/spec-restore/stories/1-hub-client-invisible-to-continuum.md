---
title: 'The hub's client is invisible to continuum'
type: 'bugfix'
created: '2026-12-19'
status: 'done'
baseline_commit: '928ede284978732f263a4dd22669e3160992ae6c'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-restore/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** After a reboot continuum skips its restore because it counts the hub's `tmux -C attach-session ...` client as a second tmux server (GitHub issue #96; 21 saved tabs came back as 1).

**Approach:** The hub starts that client with a different `argv[0]`, so no command line of tabrail's starts with `tmux`; the process, its pipes and its behaviour stay the same.

## Boundaries & Constraints

**Always:**
- `std::os::unix::process::CommandExt::arg0` on the `Command::new("tmux")` of `src/hub.rs:34`, a name that does not start with `tmux` (for example `tabrail-hub-tmux`); the executable stays `tmux` (`/proc/PID/comm`, `pgrep -x tmux`).
- The test copies continuum's `all_tmux_processes` (`ps -u $UID -o "command pid" | grep "^tmux" | grep -v "^tmux source"`) and, where `~/.tmux/plugins/tmux-continuum/scripts/helpers.sh` exists, also sources it and calls `number_tmux_processes_except_current_server` with `TMUX` naming the throwaway server: with a hub and one attached client it is 1, before the change 2. The test's own tmux processes are told apart from the user's by a throwaway `TMUX_TMPDIR`; never count or touch her live server's processes.
- What finds the hub's client by its command line goes by `-f attach-session` or by parent pid (`test/tabrail-hub-test:36`); `grep -rn 'tmux -C\|attach-session\|ignore-size' test tabrail-* src` once and fix each hit that needs a `tmux` prefix. `tabrail-perf-test-mem` and the pss counts count clients: check they still find it.
- README: a "restore after a reboot" paragraph (continuum counts `^tmux` processes; the hub's client is named `tabrail-hub-tmux`; a server with no session exits at once with `exit-empty on`, so a wrapper that starts the server first and waits for the restore waits for nothing, and a start script that owns the restore must set `exit-empty off` until the restore is done); the README line at 579 about the old resurrect entry stays true. AGENTS.md: the pitfall (continuum counts every process of the user whose command starts with `tmux`; name any long-lived tmux client of ours otherwise). CHANGELOG line and a `Check:` bullet (`ps -u $UID -o command | grep '^tmux'` shows no `-C attach-session`; after the next reboot the tabs are back with `@continuum-restore on`).

**Never:** a `tabrail-start` script, a change to vmConfig, a hub change beyond the name, a test against the user's tmux.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Count | throwaway server, one hub, one attached client | continuum's pipeline lists the client only | N/A |
| Hub works | sidebars, notifications, hub gone with its session | `tabrail-hub-test` unchanged green | N/A |
| Two sessions | two hubs | still no `^tmux` hub line | N/A |

</frozen-after-approval>

## Code Map

- `src/hub.rs:34` the spawn; `src/link/dial.rs` starts the hub; `test/tabrail-hub-test` (:36 `pgrep -P ... -f attach-session`); `README.md:579`; `AGENTS.md` pitfalls; `CHANGELOG.md`.

## Tasks & Acceptance

**Execution:**
- [x] `src/hub.rs` -- `.arg0(...)` on the client's `Command`
- [x] `test/tabrail-hub-test` (or a new `-continuum` test file beside it) -- the count checks
- [x] README, AGENTS.md, CHANGELOG -- as above

**Acceptance Criteria:**
- Given a hub running on a throwaway server, when continuum's process pipeline runs, then no line is the hub's client and the count it would use is not above 1 with one attached client.
- Given the change, when `cargo test` and every `test/*-test` run one at a time, then no FAIL.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-hub-test`, `tabrail-perf-test-mem-test`, `tabrail-restore-test`, `tabrail-dash-test`, then the rest, one at a time -- expected: no FAIL.

## Implementation Notes

- **The change:** `src/hub.rs` starts the client with `.arg0("tabrail-hub-tmux")` (`CommandExt`), 99 lines. The new test `test/tabrail-hub-continuum-test` was written first and run on the old code: continuum's count read 2 (the client line `tmux -C attach-session ...` and the user's attach client), its own `number_tmux_processes_except_current_server` said 2, and the hub-client and second-session checks failed; after the change the count is 1 and all six checks pass.
- **The test** copies continuum's `ps -u UID -o "command pid" | grep '^tmux' | grep -v '^tmux source'` and, where the plugin is installed, sources its `helpers.sh` and calls its own `number_tmux_processes_except_current_server` and `another_tmux_server_running_on_startup` (a subshell, `TMUX` naming the throwaway server), both through a stub `ps` that keeps only processes whose environment names the test's `TMUX_TMPDIR` and drops the outer server: the user's own tmux is never counted or touched. A positive control shows the stub lists the hub's client under its new name, so its absence from the pipeline is the name's doing. A second session adds a second hub and the count stays 1. The reader bar is kept (a user runs one).
- **What the story got wrong:** `comm` does not stay `tmux`: tmux names its process after `argv[0]`, so `/proc/PID/comm` is `tabrail-hub-tmu` (15 characters); `/proc/PID/exe` is still `/usr/bin/tmux` and the arguments are unchanged. Before the change `comm` was `tmux: client`, so `pgrep -x tmux` never matched a client. Nothing in the repo or in vmConfig goes by `comm` for tmux (`src/conn/procs.rs` reads it for ssh); the test asserts `exe` and prints `comm`.
- **Who finds the hub's client:** `grep -rn 'tmux -C\|attach-session\|ignore-size' test tabrail-* src` has one hit that needs the name, `test/tabrail-hub-test:36` (`pgrep -P HUB -f attach-session`), which still works; `tabrail-perf-test-mem` and the pss counts find processes by their parent and by `TMUX` in their environment, never by name; the `@resurrect-processes` entry `~attach-session -f ignore-size,no-output->...` still matches the new command line text too.
- **Limits, documented:** only the long-lived client is hidden; a short `tmux` call of a script (`tabrail-tmux ensure`, a sidebar's start, the corner watcher) is a `^tmux` line while it runs, so a `ps` sample at that moment can still count it (tabrail-tmux waits for a restore, continuum samples once at start); continuum's late-reload check `another_tmux_server_running` compares the count with `tmux list-clients`, which counts the hub's control clients, so the rename can hide a second server there, which nothing of ours uses. Neither can be measured without a reboot; the Check is the next one.
- **Verification:** `cargo test` 364; the whole `test/*-test` set one at a time with her groups file's hash around each (below), `tabrail-perf-test 5 75` once.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the stub `ps` could hide the hub's client by accident, so the count checks would pass without the rename (gap: medium) | medium | patch | a positive control: the stub lists the client as `tabrail-hub-tmux ...` |
| the README, the Intent and the CHANGELOG said no command line of tabrail's starts with `tmux`; short calls still do (gap, blind: medium) | medium | patch | "no long-lived process"; the residual race is in the notes and AGENTS.md |
| continuum's late-reload check compares with `tmux list-clients`, which counts the hub's clients (gap, blind: low) | low | document | AGENTS.md and the notes; nothing of ours uses it |
| the two-session check did not wait for the second hub; checks could pass before the client existed; three `ps` samples per check (blind: low) | low | patch | `within` polling, the client must be attached first |
| only the hub-only configuration was counted (gap: medium-low) | low | patch | the reader bar kept; `grep` finds one long-lived tmux child in `src` |
| the CHANGELOG go-live ran `cargo` in the caller's directory; its Check could not list the renamed client (blind, gap: low) | low | patch | `cd ~/Dev/tabrail && ...`; `pgrep -af tabrail-hub-tmux` added |
| the frozen story says `comm` stays `tmux` (gap: low) | low | document | the notes; the test asserts `exe` |
| `tabrail-perf-test-mem-test` cannot fail for the rename (gap: low) | low | document | it finds the client by parent and environment, never by name |

