---
title: 'The connections panel'
type: 'feature'
created: '2026-12-16'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Which SOCKS tunnel, jump chain and VPN is up, and what each one forwards, means `ps` and a look at the ssh config; when the egress pair (SOCKS and privoxy) is down, everything fails and nothing says why (SPEC CAP-7, CAP-6).

**Approach:** A fourth dashboard panel (a mode of the `tabrail` binary, like story 2's) that reads the machine itself while the page is shown, every 2 s, and lists: the egress pair first (names and ports from the global option `@tabrail_egress`, default `jump:5050 privoxy:8118`), then every Host of the ssh config with a `DynamicForward` or `LocalForward` as up, degraded or down, then VPN interfaces and interactive ssh sessions. A tunnel is running when an `ssh` process names its Host as its last non-option argument; its forwards are bound when a listening socket on the port is held by that process. Ages count from the process start. `j`/`k` and the arrows move `❯`; `Enter` shows the row's details on the panel's last row (hop chain from `ProxyJump`, each forward bound or not, pid, age), and for a session also goes to its tab. Layout and focus order: dashboard-layout.md, the focus key now visits four panels, story 5's grow key works on this one.

## Boundaries & Constraints

**Always:**
- Local and read-only: `/proc/<pid>/cmdline`, `ppid` and `fd` for processes, `/proc/net/tcp` and `tcp6` with the fd socket inodes for bound ports, `/sys/class/net` for VPN interfaces (`tun*`, `wg*`, `tailscale*`, `ppp*`, up), the ssh config read as text (path overridable by `TABRAIL_SSH_CONFIG` for tests). It never runs `ssh` (not `ssh -G`, which runs `Match exec`), never connects, probes or does a SOCKS handshake, forks no `ps` or `ss` per tick.
- Up means a process holds it and its ports are bound, not that traffic flows. `ssh -W` ProxyJump helpers are plumbing: no rows, their hop appears in the chain of the host that names it.
- Names, ports, hops and ages only: never an argv, a key path (`-i`) or a token on screen.
- Hidden page: nothing read, no tick (shown.rs). Changed lines only. It dials the session's hub, no control client of its own; it never sets `@sidebar` and starts no sleep child named as the binary (story 2's rules). `stty -ixon icrnl`, whole escape sequences, `❯` only while it holds the keyboard (story 1's key).
- The repo is public: tests, fixtures, README, CHANGELOG and the PR use synthetic names (`tun-a`, `hop-1`, `10.9.0.1`), never one from Lynn's config.
- `@tabrail_egress` into AGENTS.md's option list; the focus order and the layout in `tabrail-dash`; files under 100 lines; README and CHANGELOG.md.

**Never:** start, stop or reconnect a tunnel; a probe through one; a row per `ssh -W` helper; a `ps` or `ss` fork per tick; test on the default socket; any real ssh.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Tunnel up | stand-in `ssh -o BatchMode=yes tun-a`, forwards bound | `▲ tun-a` with age | N/A |
| Degraded | process runs, one forward port not bound | `◐`, the unbound port in the details | N/A |
| Down | Host in the fake config, no process | `▼`, dimmed, after the up ones | N/A |
| Egress pair | `@tabrail_egress` on test ports, both bound | first two rows, up | one not bound: that row `▼` in red |
| Helper | stand-in `ssh -W [h]:22 hop-1` | no row; `via hop-1` in the host's chain | N/A |
| Session | stand-in `ssh host-x` under a tmux pane | a session row; `Enter` shows that tab | no pane ancestor: details only |
| VPN | fake interface dir with `wg-a` up | a VPN row up | down: a dim row; none: no row |
| Secrets | argv with `-i /tmp/key-x` | neither path nor argv on screen | N/A |
| Many | 40 Hosts in the fake config | count line, `+N more`; grown (story 5) lists all | N/A |
| Keys | `j`, `k`, `Enter`, focus key, grow key, no mouse | `❯` moves; details; focus visits 4 panels; panel fills the page | no rows: nothing |
| Hidden | page not shown | no read, no wake-up | N/A |
| No config | `~/.ssh/config` missing | egress pair, VPNs and sessions still show | N/A |

</frozen-after-approval>

## Code Map

- `src/main.rs`, `src/shown.rs`, `src/draw.rs`, `src/input.rs`, `src/turn.rs` -- mode switch, shown/hidden, changed-lines drawing, keys; story 2's agents mode and story 4's CI mode are the patterns (both land before this story).
- `src/link.rs`, `src/hub.rs` -- the hub connection; `src/model.rs` -- `FIELDS` grows at its end for `pane_pid` (a session's tab: a pane pid is an ancestor of its ssh).
- `src/ssh.rs` -- the sidebar's ssh naming and the list of ssh options that take a value (`VALUED`): a last non-option argument needs the same table.
- `tabrail-dash` (story 1, 5) -- the panel list, the focus order, the grow key; the fourth pane is split off the bottom area beside btop.
- `test/tabrail-shown-test` -- how wake-ups are counted for a hidden panel; `test/tabrail-test-lib`; stories 2 and 4's tests for the panel test style.

## Tasks & Acceptance

**Execution:**
- [ ] new `src/conn*.rs` -- the ssh config catalog, `/proc` scan, bound ports, interfaces, rows, order, details, keys.
- [ ] `src/main.rs`, `src/model.rs` -- the mode switch; `pane_pid` at the end of `FIELDS`.
- [ ] `tabrail-dash` -- the fourth pane, the focus order of four, story 5's grow key on it.
- [ ] `test/tabrail-dash-conn-test` (new) -- the matrix rows with stand-in `ssh` processes whose cmdline reads like ssh's with synthetic argv (a helper that sets its own cmdline), loopback listeners and a fake config and interface dir; keys only, no mouse.
- [ ] `README.md`, `AGENTS.md`, `CHANGELOG.md` -- the panel, `@tabrail_egress`, `TABRAIL_SSH_CONFIG`, one line.

**Acceptance Criteria:**
- Given stand-in processes and a fake config, then a tunnel with bound forwards reads up with its age, one with an unbound port reads degraded, one without a process reads down and sorts after the up ones, dimmed.
- Given `@tabrail_egress` on test ports, then the pair is the first two rows; with one port unbound that row is down and red.
- Given a `ssh -W` helper, then no row exists for it and its hop shows in the chain.
- Given an argv with `-i /tmp/key-x`, then `capture-pane` of the whole page holds neither the path nor the argv.
- Given the keyboard in the panel and no mouse event, then `j` and `k` move `❯`, `Enter` shows the details (and a session's tab), the focus key visits agents, CI, connections, system, and the grow key makes the panel fill the page.
- Given the page hidden, then the panel makes no wake-ups (counted as `tabrail-shown-test` does) and reads nothing.
- Given the whole page, then the session has still one tabrail control client and three runs of `tabrail-perf-test 5 75` are within noise of three runs on the release branch before this story (state both; limits that `main` already misses stay as they were).

## Design Notes

A stand-in ssh needs `/proc/<pid>/cmdline` to read `ssh -o BatchMode=yes tun-a`: `exec -a` sets only argv0, so use a helper that rewrites its own title (`perl -e '$0="ssh -o BatchMode=yes tun-a"; sleep'` does on Linux) and split a lone argument on spaces when it holds them. Match a process to a Host by its last non-option argument, using `VALUED` to skip option values, and a session by an argument that is no catalog Host. Bound port of a pid: the pid's socket inodes (`/proc/<pid>/fd`) against the LISTEN rows of `/proc/net/tcp` and `tcp6`; `127.0.0.1:P` and `[::1]:P` both count.

## Verification

**Commands:**
- `cargo build --release --offline` and `cargo test --offline` -- expected: no warnings, pass.
- `./test/tabrail-dash-conn-test`, `tabrail-dash-test`, `tabrail-dash-agents-test`, `tabrail-shown-test`, one at a time, then `./test/tabrail-perf-test 5 75` -- expected: no FAIL.
