---
title: 'The connections panel'
type: 'feature'
created: '2026-12-16'
status: 'done'
baseline_commit: '2d72969bbaf4df66a60b1c87b42448ed51dc075a'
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
- [x] new `src/conn*.rs` -- the ssh config catalog, `/proc` scan, bound ports, interfaces, rows, order, details, keys.
- [x] `src/main.rs`, `src/model.rs` -- the mode switch; `pane_pid` at the end of `FIELDS`.
- [x] `tabrail-dash` -- the fourth pane, the focus order of four, story 5's grow key on it.
- [x] `test/tabrail-dash-conn-test` (new) -- the matrix rows with stand-in `ssh` processes whose cmdline reads like ssh's with synthetic argv (a helper that sets its own cmdline), loopback listeners and a fake config and interface dir; keys only, no mouse.
- [x] `README.md`, `AGENTS.md`, `CHANGELOG.md` -- the panel, `@tabrail_egress`, `TABRAIL_SSH_CONFIG`, one line.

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

## Implementation Notes

- **Process:** implemented inline, not through the step-03 subagent: the spec's Verification names the tests, which here run one at a time with the
  groups file hashed around each, and the orchestrator's eight points for story 6 are not in the frozen text. The reviewers are read-only subagents.
- **Layout (`tabrail-dash-build`, new, sourced):** the window is agents and CI over connections and system. `build` splits connections under agents,
  system beside connections, CI beside agents (pane order agents, ci, conn, system). `size` gives btop 80 columns or 55% of the page, whichever is more, but
  leaves connections 24, and 45% of the rows or what keeps 24 (the old rule). It sizes for the page the window will have: `toggle` builds before the sidebar
  exists and tmux then scales every pane beside it (73 columns came out of 88), so the columns are scaled up by the ratio, as the rows are for the reader.
  At the 160x46 of the tests the system panel is 81x24+ and connections about 51 wide. A page too narrow for both (under about 105 columns) gives btop what is
  left and btop says "too small" itself; below 50 no dashboard is made. The panel's name is `conn` (`@dash_panel`, `--conn`, `prog`).
- **Grow for four cells (`tabrail-dash-grow`):** `fill` passes `-x` only where the panel's row mate exists (agents with CI, conn with system) and `-y` only where the
  other row has a panel, so a panel alone in its row never climbs to the sidebar's split and a three-panel dashboard from before this story grows as it did.
  `@dash_big` holds `PWxPH CW SH SW` (the CI width, the bottom row's height, the system width); `shrink` scales all three by the page, restores the row height first, then
  CI's, then system's width, and takes the default (`dflt`: 55% / 45% / 80 columns) for any that is two cells or fewer or missing (an old three-field value).
- **Focus and mouse:** `PANELS` has four names and `focus` counts them (it hardcoded three). `TOLD` has `conn`; btop stays out. `MouseDown1Pane` leaves a press into
  a panel that holds the keyboard to the program for agents and conn (a press on a row selects it and shows its details, as the agents panel shows the tab); any
  other press into a panel not grown grows it.
- **The panel (`src/conn.rs`, `src/conn/*`):** every 2 s while shown `scan.rs` reads `@tabrail_egress` (one `display`), the ssh config as text (`config.rs`),
  `/proc` for the user's `ssh` processes (`procs.rs`: argv words only, the destination as ssh reads it, `-W` marking a helper), `/proc/net/tcp`/`tcp6` LISTEN rows with
  the socket inodes of each process's `fd` (`net.rs`), `/sys/class/net` for VPNs, and, only if a session runs, one `list-panes -s` whose pane pids are matched with the ssh pid
  and its ancestors. `rows.rs` builds and orders (pair, then up and degraded by name, then down); `screen.rs` draws, `select.rs` handles keys and presses. Hidden: `Shown::wait`
  blocks, so nothing is read or woken (tested with `/proc` counters), and a scan runs at once on the first shown turn. It forks nothing (tested: the children's counters do not move).
- **Deviations, each for a reason:** (1) the destination is the first word that is no option and no option's value (as `ssh.rs` reads it), not the last non-option word the
  Design Notes say: with a remote command (`ssh host uptime`) the last word is the command. (2) `pane_pid` is asked once for the panes of the session when a session runs, not
  added to `FIELDS`: every sidebar's reply keeps its size and `tabs()` keeps one pane per window, so a session in a split pane would be lost. (3) Details wrap at their ` · `
  into the rows above the last (at most half the panel) when one row cannot hold them: the panel is about 50 columns beside btop, and a tunnel with two forwards is over 80
  characters; on a wide (grown) panel it is the one last row the spec names. (4) An egress row's age comes from a process named as the row (an ssh whose destination is it, or
  one called so, privoxy) that holds its port; a listener of another user shows `up` with no age. (5) `Include` is not followed (README says so).
- **Public repo:** every name in code, tests, docs and this text is synthetic (`tun-a`, `hop-1`, `10.9.0.1`, `jump`, `privoxy` as the option's default). `tabrail-test-lib` points
  `TABRAIL_SSH_CONFIG` and `TABRAIL_NET_DIR` at nothing for every test, so none reads her config or interfaces, and `TABRAIL_CONN_MARK` (a word the stand-ins add after their destination) limits the
  panel to processes that carry it, so the machine's own ssh sessions are no rows of a test. (The first version let them show and said no check counts rows;
  four checks did, and failed with her 36 sessions running: fixed in `lde/dash-6-test-isolation`.)
- **Tests:** `tabrail-dash-conn-test` (+ `-keys`, `-more`, `tabrail-conn-fake`: one perl process per stand-in that rewrites its own command line and holds the listeners): 38 checks;
  `tabrail-dash-grow-test` (+ `-conn`, `-edge`, `-more`: 52 checks) for four cells (resize-while-grown scales all three sizes to the cell, for CI and for connections; connections alone in its row; the default sizes; a dashboard
  with no connections pane); the existing dashboard tests for four panels (btop at 80 columns at 132, 160 and 200). Unit tests: `conn/config`, `procs`, `net`, `rows`, `screen`, `select`, `scan`.


## Review Triage Log

Three layers (blind, edge-case, verification-gap) on one diff (the story file left out, as the claims go to the edge-case layer alone); every finding has one row,
grouped by root cause; "patch" is done in this branch. No intent_gap or bad_spec: the frozen text is followed, the four deviations are in the Implementation Notes.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| grow and shrink on a dashboard with no connections pane (the layout before this story, Lynn's live one) never run (gap) | medium | patch | `tabrail-dash-grow-test-edge`: a second session, conn killed, system, agents and CI grown on their axes (sidebar width unchanged, page height), each back to the exact layout |
| `shrink`'s default sizes (a junk `@dash_big`, a three-field one from before) untested (gap) | medium | patch | same file: `0x0 0 0 0` and `PWxPH 70 20` come back with the default CI width, bottom row height and system width, computed in the test from the rule |
| a press into the connections panel that holds the keyboard untested (`ROWS`) (gap) | medium | patch | `-more`: ❯ and the details on the pair's first row, not grown, layout as it was |
| btop's 80 columns checked at 160 columns only (gap) | medium | patch | `tabrail-dash-system-test-edge`: windows of 132, 200 and 70 columns |
| the count line's number never pinned (gap) | low | patch | the unit test asserts `3 up  1 degraded  2 down` |
| `@tabrail_egress` unset: `display -p` of an unset option may reply no line, so no rows ever (gap, edge) | medium | patch | the ask carries a `\|` as the CI panel's does; an e2e step with the option unset (`jump` and `privoxy` rows) |
| the e2e order check cannot fail (gap, blind) | low | patch | one `sed` over the synthetic names, compared to the whole expected order |
| `screen.rs` and its tests over 100 lines (blind, edge) | low | patch | `conn/detail.rs` (+ tests) |
| a press on the count row or a wrapped detail row selects the first hidden row, and a session's tab is shown (blind, edge) | medium | patch | `Select` knows how many rows are in view; unit test |
| a Host with a domain, or in another case, never matches its process, because the destination was cut to its first label (blind, edge) | medium | patch | `procs` keeps the destination as the config spells it (`ssh::address`), compared in any case; a session's name is the short form; unit tests |
| the oldest ssh to a Host is the tunnel even when an interactive one holds no ports (blind, edge) | medium | patch | the one holding most of the Host's ports, then the oldest; unit test |
| a control character in a command line, the ssh config, a tab's name or the option reaches the screen, where a terminal obeys an ESC (security review) | medium | patch | `conn/clean.rs` at each source (the destination, the config text, a tab's name, the egress option): tabs to spaces, other controls dropped; unit tests at each |
| `conn.rs` (101 lines) and `rows.rs` (100) not under 100 after the patches (review of the build) | low | patch | both 99 |
| resize-while-grown covered for CI only, not for the new pane (the orchestrator's point 1) | medium | patch | `-edge`: connections grown, window 120x40, still the page; back with the CI width, the bottom row's height and the system width scaled to the cell |
| the details wrap's comment says nothing is cut, and `not held` for `not bound` (blind, edge) | low | patch/defer | comments say what is cut; the mark for a cut block is in `deferred-work.md` |
| a window under about 77 columns got no dashboard where the old build opened one (blind, edge) | medium | patch | a narrow page gives btop what is left (its own "too small" line) and `build` fails only under 10 columns; e2e at 70 |
| the sidebar's presence read in a second tmux call after the size (blind, edge) | low | patch | one `display` with `#{P:...}`; the remaining race only makes btop wider |
| the CHANGELOG check tells her to stop her real egress tunnel (blind) | medium | patch | a throwaway `@tabrail_egress` port instead |
| the default pair encodes her real proxy chain (blind) | low | reject | `jump:5050 privoxy:8118` is the frozen text's own default and generic words (an ssh Host alias, a proxy's name); no host, customer, address or repo of hers is in the diff (scrub-checked) |
| conn tests not hermetic: `goto` gives up after 14 presses, two ports may collide (blind) | low | patch | `goto` 40, six distinct ports; no check counts rows |
| a session whose ssh is a child of the pane's shell untested (blind) | medium | patch | a second session in `bash -c 'fake; true'`: Enter shows its tab |
| a VPN is up on IFF_UP alone, a tun with no carrier included (blind) | low | patch | IFF_UP and IFF_RUNNING; unit and e2e (`tun9`) |
| `tunl0`, the IPIP tunnel, is a VPN row (edge) | low | patch | the prefix then nothing, a digit, `-` or `_` |
| the docs say every row has an age (VPN, a listener of another user have none) (blind) | low | patch | README and CHANGELOG |
| a name twice in `@tabrail_egress` gives equal keys: the selection snaps back (edge) | low | patch | a name once; unit test |
| a press during a scan waits a whole second (edge) | low | patch | the loop waits only with no key, press or note pending |
| the details are of the row the selection had before this tick's reorder (edge) | low | patch | the selection follows first, then the tail is built (twice if its size changed) |
| no CPU budget for a panel that walks /proc every 2 s (blind) | low | patch | `comm` picks before a command line is read (10 ticks in 10 s became 8, the idle check asserts 10 at most) |
| the deferred entry bundles three limits; `RemoteForward`, a unix-socket forward and the `Include` hint missing (blind) | low | patch | split into entries |
| `select.rs` copies the agents panel's; `procs::ssh` repeats `ssh.rs`'s option walk (blind) | low | reject | the fix is a refactor of two other modules; the unit tests pin the walk (flag bundles, `-W`) |
| a lone-word command line is split on spaces for the tests' stand-ins (blind) | low | reject | the Design Notes prescribe it; it only applies to a process named ssh or asked for |
| `model.rs` has no `pane_pid` though the Code Map names it (edge claim) | low | reject | own `list-panes` per scan with a session (Implementation Notes (2)): `tabs()` keeps one pane per window |
| the destination is the first non-option word, not the last (edge claim) | low | reject | Implementation Notes (1): with a remote command the last word is the command |
| the details take several rows, not the last row (edge claim) | low | reject | Implementation Notes (3): one row where it fits (the grown panel) |
| the connections test sends presses though CAP-6 says keys only (edge claim) | low | reject | presses are the thing under test (grow on press, a row, the back mark): the orchestrator's point 4 |
| a hop named only by a `-J` on a command line never shows in a chain (edge claim) | low | reject | the chain is the config's `ProxyJump` (the Intent), a helper feeds nothing |
