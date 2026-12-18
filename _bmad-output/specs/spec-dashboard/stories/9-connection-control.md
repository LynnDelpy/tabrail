---
title: 'Take tunnels up and down from the connections panel'
type: 'feature'
created: '2026-12-18'
status: 'done'
baseline_commit: '2f22ed3431564eb8a2baffcb835800edf984e778'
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
- [x] `src/ctl.rs`, `src/ctl/` (the runner: shared, see Implementation Notes; was `src/conn/ctl.rs` + a job module): option read, argument-safe spawn, session, limit, capped output, message; `conn/select.rs`: `u`, `d`, `y`, pending confirm; `rows.rs`: the host of config rows; `screen`/`detail`: the message row.
- [x] `test/tabrail-conn-ctl-fake`, `test/tabrail-dash-conn-test-ctl` (new, sourced by `tabrail-dash-conn-test`), unit tests; `README.md`, `AGENTS.md`, `CHANGELOG.md`.
- [x] `~/Dev/vmConfig/tabrail-conn/ctl` (vmConfig PR #54, merged; + its own test with a stub `tun` and stub `ssh` first on PATH, never the real ones), the `@tabrail_conn_ctl` line in `tmux.conf`.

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

## Implementation Notes

- **Process:** implemented inline; the reviewers are three read-only subagents on one diff (no test run by them, none by me while the peer's review run of the
  previous story went on: the code, a compile check and the review were done in that time, every test after "review run done").
- **The runner is shared, `src/ctl.rs` and `src/ctl/`, with no connection in it** (the peer asked: story 13 reuses it). `Req` (name, the row's text while it runs,
  argv, limit), `Ctl` (one command at a time, the question, the message, `line()`: question, else message, else `starting NAME…`), `ctl/job.rs` (the command:
  `setsid -w timeout -k 1 LIMIT PROGRAM ARGS…`, stdin `/dev/null`, stdout and stderr one pipe read by a thread, 4 MiB kept, `poll`), `ctl/note.rs` (the words of an
  end), `ctl/ask.rs` (the question's keys). The connections side is `conn/select/act.rs` (the key) and `act/plan.rs` (a pure function: row, key and the option's words
  in, `Req` and question or the refusal out, so every row and state is a unit test).
- **A process that holds the pipe, `read_to_end`:** the job does not wait for the stream to end. The reader sends chunks, `poll` takes the exit code at once and the
  text 300 ms after the exit if the stream is still held (a `sleep` the command detached without closing its fds): the panel is never past the limit. The reader reads on
  after the job is dropped, else a closed pipe is SIGPIPE at the command's next write (reviewers, high).
- **Never killed by a drop:** `Job` has a `Drop` that only reaps (a thread waits for the child); `timeout` ends it at the limit and signals its own group, so what the
  command detached with `setsid -f` outlives it (unit test with a `setsid sleep` and the group's `sleep`). The CI job's group kill is not reused.
- **A hidden page** keeps its command (`Ctl::hide`: no question, no message, `quiet`): a second `u` after hide and show says `busy: NAME`, the end says nothing, and
  the keys that came in while the page was hidden are dropped on `Wake::Again` (`In` and `Out` stay): `send-keys -t` to a hidden pane never runs a command later.
- **Esc:** `Select::leave` runs `Ctl::esc` before `grown::leave` strips the Esc: where it is not the page's (not grown, or a question open or a `d` before it in the
  batch) it becomes `Char` of the ESC byte and answers in its place in the order. On a grown page, `d` then Esc in one read leaves the Esc a cancel and the page grown.
- **`Key::Char`:** `input/keys.rs` reads any printable ASCII but `j` and `k` as a key (any other key cancels a question), so `input/tests.rs` no longer says that an `x`
  is nothing (control bytes, DEL and a multi-byte letter still are); the three panels' `match` has `Key::Char(_)` in the arm of the routed keys.
- **After a command ends** the panel scans at once (`Ctl::ended`, conn.rs), and the loop waits 200 ms instead of 1 s while one runs; a key of the same turn clears the message
  before it is seen unless the tick comes after the keys (it does).
- **The last row wraps** a question or a message at its blanks (`detail::wrap`), up to half of the panel's rows, the end kept: `stop jump? all egress leaves through it,
  y/n` is 44 columns.
- **`Row.host`:** the config's Host a row is: a tunnel's, and an egress name that is one (`jump`; not `privoxy`). `conn/rows/find.rs` holds `to` and `ssh` (moved to keep
  `rows.rs` under 100). The host must also pass `ctl::word` (no blank, control character or leading dash): a `Host -oProxyCommand=x` of a config is a row but takes no key.
- **The wrapper (`~/Dev/vmConfig/tabrail-conn/ctl`):** `tun NAME` starts (the story says `tun start NAME`, a word `tun` does not have: `start` is its default), and
  `down` kills by its own anchored `pkill` for tun-* as for `jump` (`tun stop`'s pattern is not anchored and could match a wrapper under a path with `ssh` in it). Its
  patterns end with `$TABRAIL_CONN_MARK` when set, which only its test sets: a stub is never mistaken for her real `ssh -N jump` (the first draft of the test could have
  killed it, reviewers, high) and the test checks that every real tunnel is alive at the end.
- **Test of the page:** `test/tabrail-dash-conn-test-ctl` (sourced) with `tabrail-conn-ctl-fake`; the 15 s limit makes the hang case wait for it. No check on the 45 s limit
  other than `plan`'s unit test.
- **Found by the test run (after the reviews):** a hidden command that ended left `busy: NAME` on the row (the busy note outlived a quiet end): `tick` clears the note then,
  and the page test checks the row is the count again. The page test left tun-c up for the tests sourced after it: it ends with tun-c down and the option unset. The
  wrapper's test hung at first: the `head` behind `2> >(…)` held the caller's stderr as long as ssh lived (`ctl up jump` never returned to a `$(…)`; its stderr is `/dev/null`
  now), and the test's stub listener was freed at once (a perl socket kept in no variable); `perl -e … -N` read the stub's ssh options as perl's own (`--`).
- **Not done:** the CI panel keeps its own job (no change); the hidden `u`/`d` guard is the dropped keys, not a check in `act`.
- **Public repo:** synthetic names only (`tun-a`, `jump`, `proxy-a`, `host-x`, `db-1`).

## Review Triage Log

Three layers (blind, edge-case, verification-gap) on one diff and the wrapper with its test; every finding has one row. No intent_gap or bad_spec.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the wrapper's test could kill her real `ssh -N jump` (gap, edge) | high | patch | patterns end with `$TABRAIL_CONN_MARK` (the test's word), `-u` the user, the dots escaped; the stubs carry the word; the test checks real tunnels are alive at the end |
| surplus arguments start the command; the test case would fail (gap, edge) | high | patch | `(( $# == 2 ))` in `ctl`; refusals with blanks and a newline in a name are tested |
| hide forgets the running command: a second one starts beside it (gap, edge) | high | patch | `Ctl::hide` keeps `run` and sets `quiet`; unit test and an e2e step (hide, show, `u`: `busy: tun-c`) |
| the reader thread ends on the first failed send, the command meets SIGPIPE (gap, blind, edge) | high | patch | the thread reads on; `own.rs` drops a job whose command writes after the drop |
| Esc is stripped before the question exists: `d`, Esc stays open; `d`, Esc, `y` runs (gap, edge) | high | patch | `Ctl::esc(keys, big)` turns it into a `Char` where it is not the page's; unit tests of the order |
| the hub lost reads as no option (blind, edge) | low | patch | `command()` is `None` then: `tmux did not answer` |
| a command ended, the rows are stale: a second `u` starts again (blind) | medium | patch | `Ctl::ended` makes the panel scan at once; the e2e checks the row from /proc |
| `Char` behind a move starts a command on a panel the keyboard leaves (blind, edge) | medium | patch | `Key::Char(_)` is in the "typed behind a move" guard |
| the message a key of the same turn clears is never seen (blind) | low | patch | `tick` after the keys |
| flaky drop test: the pid read before the shell is gone (blind) | low | patch | it waits for the process to end |
| the `d`, Esc check settles 0.8 s, tmux holds an Esc 0.5 s (blind) | low | patch | `KS=1.5` as `-more` does |
| the EXIT trap kills a reused pid (blind) | low | patch | it kills a pid only if its command line is `sleep 600` or ends with the mark |
| stdin `/dev/null` and a session of its own have no test (gap) | medium | patch | `own.rs` (unit) and the fake's `env` file (e2e) |
| the name validation is untested where it is wired (gap) | medium | patch | `act/plan.rs` with unit tests: `-oProxyCommand=x`, blanks, a newline, an escape |
| keys sent to a hidden pane run later (gap) | medium | patch | `Wake::Again` drops them (not `In`, `Out`); e2e sends `d y` to the hidden pane |
| AC "the other panels keep updating" (gap) | low | patch | the CI panel's fake run counts while the command hangs |
| `d` on a degraded tunnel, `u` on a down jump host untested (gap) | low | patch | `plan` tests and an e2e `d` on tun-b |
| `pick` clearing the question untested (gap) | low | patch | `select/tests.rs`; any key also cancels through `take` |
| the limits and the 45 s are loose in the page test (gap) | low | patch | `plan` asserts 45 and 15; the page test wants 14 to 19 s for the hang and `up` within 6 s, and a held output leaves the row down |
| `tun stop` uses an unanchored pattern; the reason of a failure is lost (edge) | medium | patch | the wrapper kills by its own anchored pattern; the reason is printed before the hint |
| 125 to 127 and a flood lose their line, undocumented (edge, gap) | low | patch | words in `note.rs` (`the command could not run`), README and CHANGELOG |
| the question is cut off in a narrow panel (edge) | low | patch | `detail::wrap`, the end kept |
| README/CHANGELOG say `default` command, `ctl.rs` says the CI panel is to use it (gap, edge) | low | patch | reworded |
| the awk reads `Host` case-sensitively (edge) | low | patch | `tolower`; `Host=x` and a `Host a b` line with `tun-b` second stay as `tun` itself reads them |
| the stderr of a detached `ssh` is a deleted file for good (edge) | low | patch | `head -c 2048` takes the first lines, ssh ignores the EPIPE after |
| a `tun` that runs on after the limit; the temp file left by the KILL (edge) | low | reject | `tun` runs in a session of its own by the spec; the row follows `/proc` and shows the tunnel when it is up; a `/tmp/tmp.*` file |
| one leaked thread and fd per held stream (blind) | low | reject | bounded by the holder's life; documented in AGENTS |
| the stop pattern also matches an interactive `ssh jump` or a `-W` helper (edge) | low | reject | the spec's own pattern; her config has no `ProxyJump jump` |
| no `tmux.conf` line yet (gap) | medium | patch | part of the vmConfig change, not of this PR |
