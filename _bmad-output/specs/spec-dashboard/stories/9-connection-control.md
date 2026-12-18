---
title: 'Take tunnels up and down from the connections panel'
type: 'feature'
created: '2026-12-18'
status: 'ready-for-dev'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The connections panel only shows tunnels; Lynn wants to take them down and up from the dashboard (SPEC CAP-9).

**Approach:** `u` and `d` on a row run one external command named by the tmux option `@tabrail_conn_ctl` as `CMD up NAME` or `CMD down NAME` (NAME the ssh config's host word); `d` asks `y/n` on the panel's last row first; the command's last stdout line is shown there. tabrail never runs `ssh` itself. The default command is a wrapper in `~/Dev/vmConfig` over her `tun` script and the jump host.

## Boundaries & Constraints

**Always:**
- Rows that are an ssh host of the config (a tunnel, the egress pair's jump host) take `u`/`d`: `u` only where it is down, `d` only where it is up or degraded; any other row (privoxy, a VPN interface, a session) and any other state says so on the last row and runs nothing. A `Row` has no host field today (`conn/rows.rs:17-28`: `key`, `name`; a session's name is `ssh {host}`, the egress name may be a process): add the host to rows that are config hosts only.
- Verb and name reach the command as arguments, never joined into a shell string; the name is validated like `is_id` does for ids (`conn/config.rs:48` filters only `*?!`, `clean/clean.rs:4` control characters): no newline, no leading dash, no space.
- `d` asks first, always: `stop NAME? y/n`, and for the egress pair's ssh host `stop NAME? all egress leaves through it, y/n`. `y` runs it; Esc, `n` or any other key cancels and is not used otherwise. Esc is stripped before the select code (`grown::split`, `grown.rs:30-31`, called at `conn.rs:70`): handle a pending confirm before it. A move (`pick`, `conn/select.rs:47`) clears a pending confirm.
- One command at a time (a second key says `busy: NAME`). The command runs under `timeout -k 1 LIMIT` (up 45 s, down 15 s), in a session of its own, with stdin `/dev/null`, stdout read capped at 4 MiB, its stderr read as well (the CI job nulls it: `ci/job.rs:30`). It is not killed when the page is hidden or the panel exits: the CI job's `Drop` (`ci/job.rs:75-79`) kills the group, and a wrapper killed half way never detaches its ssh. The result of a hidden page is dropped. The panel waits on its stdout (`read_to_end`, `ci/job.rs:35`, waits on every holder): the wrapper closes its fds on what it detaches and a test proves a detached process holding nothing survives the limit and one that holds stdout does not stall the panel past it.
- The last row shows `starting NAME…` or `stopping NAME…` while it runs, then its last stdout line (or `NAME: failed (code N)` with the last line of what it printed), until the next move or key. The row's state (up, degraded, down) still comes from `/proc` at the next scan (2 s), never from the command's output.
- `@tabrail_conn_ctl` unset or empty: `u`/`d` say `no @tabrail_conn_ctl (README)`. The option is read through the hub each time (as `ci/source.rs:63`, `conn/scan.rs:43` do), so a change needs no restart.
- The default command is `~/Dev/vmConfig/tabrail-conn/ctl` (its own `lde/` branch, commit, push, `gh pr create`, `gh pr merge --merge`, `git switch main && git pull --ff-only`, end on main; the option line in `tmux.conf`). `ctl up|down NAME`: for a `tun-*` host it calls `tun start|stop NAME` with stdin `/dev/null`, `SSH_ASKPASS_REQUIRE=never` and no tty (`setsid`), so it can never prompt, and a host that needs a password prints `run "tun NAME" in a shell`; for `jump` it starts `ssh -N jump` with `setsid -f`, `-o ConnectTimeout=30`, all fds redirected, and waits up to 10 s for the SOCKS port before it says `jump up`; stop is `pkill`/`pgrep` on the ssh process whose last argument is the host, with a pattern that never matches the wrapper's own command line. It refuses a name that is not `jump` or a `tun-*` host of the ssh config. Never `tun ls` (it runs `ssh -G`).
- README, AGENTS.md (`@tabrail_conn_ctl`), the contract comments of `conn.rs:5-6` and `scan.rs:3-4` ("runs nothing") rewritten: the scan still forks nothing, the key may run the command; CHANGELOG.md line and a `Check:` bullet (see below); tests on throwaway servers.

**Never:** a real `ssh`, `tun`, network or `gh` in a build or test; tabrail running `ssh`; a `u`/`d` on a hidden page; a command line, key path or token on the screen; state taken from the command's output; killing a tunnel by a time limit.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Up | `u` on a down tunnel, fake command ok | command ran once as `up tun-a`, last row `starting tun-a…` then its line; the stand-in comes up, the row turns up within 2 scans | N/A |
| Down confirmed | `d` then `y` on an up tunnel | `stop tun-a? y/n` then `down tun-a` ran once | N/A |
| Down cancelled | `d` then Esc, `n` or `j` | nothing ran, the prompt is gone | N/A |
| Jump host | `d` on the egress pair's ssh host | the prompt names that all egress leaves through it | N/A |
| Wrong row | `u` on privoxy, a VPN, a session; `u` on an up tunnel; `d` on a down one | a last-row line why, nothing ran | N/A |
| No option | `u` with `@tabrail_conn_ctl` unset | `no @tabrail_conn_ctl (README)` | N/A |
| Failure | fake exits 3 printing `needs a password` | `tun-a: failed (code 3): needs a password` | rows unchanged |
| Hang | fake sleeps past the limit | killed at the limit, `tun-a: timed out`, a detached `sleep` of its own session still lives | N/A |
| Busy | `u` while one runs | `busy: tun-a`, no second start | N/A |
| Hidden | page hidden while it runs | it finishes, nothing is drawn, no new start while hidden | N/A |

</frozen-after-approval>

## Code Map

- `src/conn.rs` (99, no room), `conn/select.rs` (77: keys, `pick` :47-50, `Select` struct :8-15, `show` :54), `conn/rows.rs` (99, `Row` :17-28, `Kind`: Egress, Tunnel, Vpn, Session :12; tunnel `name` is the Host :74, session `ssh {host}` :81, egress may be a process :57), `conn/detail.rs` (68; `tail` :49-65 and `screen.rs:43-46` draw the last row: reuse for the message or add a field), `conn/config.rs` (98), `conn/procs.rs` (99), `conn/scan.rs:43` (option read through the hub). New code goes in new files (`conn/ctl.rs` and a job of its own).
- `src/ci/job.rs` (82): `Job::start` takes one string, runs `timeout -k 1 LIMIT+3 sh -c` in its own process group (:27-29), caps output at 4 MiB (:11,35), stderr null (:30), `poll` (:44), `Drop` kills the group (:75-79); `read_to_end` waits for every holder of stdout. Reuse the shape, not the Drop.
- `tabrail-dash-conn-test`, `-keys`, `-more` and `test/tabrail-conn-fake` (stand-in `ssh` processes with a rewritten cmdline, loopback listeners, `TABRAIL_SSH_CONFIG`, `TABRAIL_NET_DIR`, `TABRAIL_CONN_MARK`): add a fake control command beside it (logs its arguments, prints, fails, hangs, detaches by files, as `tabrail-dash-ci-fake` does) and a stand-in that comes up when `up` ran.
- `src/conn/select/tests.rs:6`, `conn/screen/tests.rs:22`, `conn/detail/tests.rs:6` build `Row` literals: a new field touches them.
- `~/Dev/vmConfig/tun` (read it: `start` with no arguments runs `setsid -w ssh -o ConnectTimeout=30` per host with `SSH_ASKPASS_REQUIRE=never`; with names it runs ssh in the foreground and may prompt; `stop` is `pkill -f "ssh.* NAME$"`), `tabrail-ci/source` for the vmConfig script style and its test.

## Tasks & Acceptance

**Execution:**
- [ ] `src/conn/ctl.rs` (+ a job module): option read, argument-safe spawn, session, limit, capped output, message; `conn/select.rs`: `u`, `d`, `y`, pending confirm; `rows.rs`: the host of config rows; `screen`/`detail`: the message row.
- [ ] `test/tabrail-conn-ctl-fake`, `test/tabrail-dash-conn-test-ctl` (new, sourced by `tabrail-dash-conn-test`), unit tests; `README.md`, `AGENTS.md`, `CHANGELOG.md`.
- [ ] `~/Dev/vmConfig/tabrail-conn/ctl` (+ its own test with a stub `tun` and stub `ssh` first on PATH, never the real ones), the `@tabrail_conn_ctl` line in `tmux.conf`.

**Acceptance Criteria:**
- Given a fake command and a stand-in tunnel that is down, then `u` runs it once as `up tun-a` and the panel shows its message; the stand-in coming up turns the row up by the next scan.
- Given `d`, `y` on an up tunnel, then `down tun-a` ran once; with Esc, `n` or `j` instead, nothing ran.
- Given the jump host, then the prompt names the egress; given privoxy, a VPN or a session, then nothing runs and the last row says why.
- Given a fake that hangs, then it is killed at the limit, the panel and the other panels keep updating and a process it detached still lives.
- Given the page hidden while a command runs, then it finishes unkilled and no new one starts.
- Given the wrapper with stub `tun` and `ssh`, then `up`/`down` call them with no tty, an unknown name is refused, and a stub that wants a password gives the message.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-dash-conn-test`, `tabrail-dash-test`, `tabrail-dash-grow-test`, `tabrail-dash-ci-test`, the vmConfig wrapper's test, one at a time -- expected: no FAIL.

**Check (for Lynn, in the CHANGELOG):** tmux's environment can differ from her shell's (`SSH_AUTH_SOCK`, her ssh agent): before trusting `u`, start one tunnel by hand through tmux, `tmux run-shell "~/Dev/vmConfig/tabrail-conn/ctl up tun-NAME"`, then `d` and `y` on it from the panel; `jump` needs her agent too.
