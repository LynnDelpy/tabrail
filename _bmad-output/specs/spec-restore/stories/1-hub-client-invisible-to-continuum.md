---
title: 'The hub's client is invisible to continuum'
type: 'bugfix'
created: '2026-12-19'
status: 'in-progress'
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
- [ ] `src/hub.rs` -- `.arg0(...)` on the client's `Command`
- [ ] `test/tabrail-hub-test` (or a new `-continuum` test file beside it) -- the count checks
- [ ] README, AGENTS.md, CHANGELOG -- as above

**Acceptance Criteria:**
- Given a hub running on a throwaway server, when continuum's process pipeline runs, then no line is the hub's client and the count it would use is not above 1 with one attached client.
- Given the change, when `cargo test` and every `test/*-test` run one at a time, then no FAIL.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-hub-test`, `tabrail-perf-test-mem-test`, `tabrail-restore-test`, `tabrail-dash-test`, then the rest, one at a time -- expected: no FAIL.
