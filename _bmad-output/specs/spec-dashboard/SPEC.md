---
id: SPEC-dashboard
companions:
  - dashboard-layout.md
  - ../spec-performance/SPEC.md
  - ../spec-memory/SPEC.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Dashboard page: agents, running CI and the host at one glance

## Why

Vision and pain for the one user of ~75 tabs and many Claude Code sessions: what is going on is spread over tabs. The sidebar shows one row per tab, so "which agents wait for me", "what CI is running, what failed", "is the SOCKS tunnel up, which VPN and jump tunnels run" and "is the VM out of memory" mean visiting tabs, a CI page, `ps` and a btop tab. Lynn wants one page to look at, with all agents, all running CI, all her jump and VPN connections and a btop on it, driven from the keyboard alone if she likes, and the tool to feel more like a dashboard.

## Capabilities

- **CAP-1**
  - **intent:** One key from any tab opens the dashboard, a page of panels (agents, CI, connections, system) in a tab of its own; the same key goes back to the tab left.
  - **success:** On a throwaway server, the key in tab 3 shows the dashboard tab with the panels of dashboard-layout.md (stories 1 to 5 build three, story 6 adds the connections panel); the key again shows tab 3; pressed ten times it never makes a second dashboard in the session.
- **CAP-2**
  - **intent:** The agents panel lists every Claude Code tab of the session, those that wait for Lynn first, with group, topic, state and time as the sidebar shows them; a click goes to the tab.
  - **success:** With four fake Claude tabs (waiting 5 min, waiting 2 min, done, working) the rows come in that order, each state text equal to that tab's sidebar status; a state change or an exited `claude` shows within 1 s; a click on a row switches to its tab as a click on its sidebar row does.
- **CAP-3**
  - **intent:** The CI panel lists the CI runs that are running, and those just finished, with name, branch or PR, stage where the source has one, elapsed time and result.
  - **success:** A fake CI command printing 3 running runs and 1 failed one shows 4 rows, the elapsed times counting each second; when the fake reports one run done its row shows the result within one refresh; a fake that hangs or exits non-zero leaves its rows with a `stale` age mark while the other panels keep updating.
- **CAP-4**
  - **intent:** The system panel shows this VM's CPU, memory, swap and busiest processes live, as btop does.
  - **success:** With the page shown, the panel is btop's own CPU, memory and process boxes, changing between two captures a second apart; with the page hidden no btop of that server exists.
- **CAP-5**
  - **intent:** Any panel takes the whole page with the keyboard and gives it back; the CI panel grown is the one page for every running CI run.
  - **success:** With 40 fake CI runs the small panel shows what its rows hold and `+N more`; clicked, it fills the page and scrolls through all 40; the grow key, or in the agents and CI panels Esc or a click on the back mark, restores the layout with the other panels' state unchanged and no pane outside the dashboard tab resized.
- **CAP-6**
  - **intent:** Everything on the page works from the keyboard alone: opening and leaving it, moving the keyboard between panels (btop's too), selecting rows, going to an agent's tab, showing a run's URL or a connection's details, growing a panel and giving it back.
  - **success:** On a throwaway server with no mouse event sent: the open key shows the page with the keyboard in the agents panel; the focus key moves it through the panels in layout order (agents, CI, connections, system, agents again) and out of a running btop; `j`/`k` or the arrows move the `❯` row in the agents, CI and connections panels; Enter in the agents panel shows that row's tab, in the CI panel shows the run's URL, in the connections panel shows the row's details (and its tab, where it has one); the grow key (Alt+o) makes the focused panel fill the page and gives it back (Esc too in the agents and CI panels; btop keeps Esc as its own); the open key returns to the tab left.
- **CAP-7**
  - **intent:** The connections panel shows every ssh connection of this VM in one place: the tunnels and jump chains the ssh config defines (running or not), a VPN interface that is up, and the interactive sessions, with the egress pair pinned first (the SOCKS tunnel and privoxy, through which everything leaves); a selected row opens its details: hop chain, each forward and whether its port is bound, age, pid, and the tab when a tmux pane is its ancestor.
  - **success:** With stand-in `ssh` processes, loopback listeners and a fake ssh config, all synthetic: a host with a forward whose process runs and whose ports are bound reads up with its age, one whose process runs but whose port is not bound reads degraded, one with no process reads down and sorts after the up ones, dimmed; the egress pair is the first two rows, down in red when its port is not bound; a `ssh -W` jump helper never has a row, its hop shows in the chain of the host that names it; an interactive session shows as a row, and Enter on it shows its tab; Enter on a tunnel shows chain and ports on the panel's last row, or rows when its dots wrap in a narrow panel; with the page hidden nothing is read; a command line with `-i /path` or a token never reaches the screen.

## Constraints

- Nothing is added to a tab switch, and spec-performance's figures at 75 tabs get no worse (switch at most 50 ms; the hook's 10 ms and the 1.5x switch ratio are already missed on main and are spec-memory story 8's, not this work's). One instance per session, never per tab, with no tmux control client of its own (the session's hub holds the one); spec-memory's budgets hold (52 MiB tabrail, 25 MiB corners, the VM has 1.4 GiB free and no swap).
- Only the page shown works: a hidden page polls nothing and runs no btop or CI command (README Fast).
- Std-only Rust has no TLS: CI data comes through an external command the user configures. tabrail ships the panel and a source-agnostic line format; the default source, a `gh` script with the repo list and the proxy default, is machine-specific and lives in `~/Dev/vmConfig` beside `journal-reader/start`. A slow or failing command marks its own rows stale with their age; it never blanks or stalls another panel or the page.
- Tests drive the CI panel with a fake CI command, as the chat test fakes `claude`. No test or build contacts a real CI, `gh` or a company service (Lynn's rule), and tests run on throwaway tmux servers (AGENTS.md).
- A CI source's credentials stay in its own tool (`gh auth`, netrc): never in a tabrail file, the repo, the journal or on screen.
- The connections panel only observes, locally: processes from `/proc` (cmdline, ppid, fds), bound ports from `/proc/net/tcp`, VPN interfaces from `/sys/class/net`, the catalog from `~/.ssh/config` read as text. It never runs `ssh` (not even `ssh -G`, which runs `Match exec`), never connects, probes or does a SOCKS handshake, forks no `ps` or `ss` per tick, and works only while the page is shown. Up means a process holds the connection and its ports are bound, not that traffic flows. It shows names, ports, hops and ages, never command lines, key paths or tokens.
- The repo is public: no real host, customer, internal address or repo name in spec, tests, fixtures, README, CHANGELOG or PR text; synthetic ones (`tun-a`, `hop-1`, `10.9.0.1`, `repo-a`). Real names appear only at runtime on Lynn's screen.
- The agents panel reads the Claude state the sidebar reads and writes none (no `@claude*` option, no new hook); for one tab it never disagrees with the sidebar, session-record corrections and the 3 s hold included.
- Keyboard design: opening the page and moving between panels are tmux bindings on unbound root `M-` keys, guarded by `#{@dash}` (Lynn's prefix is `None`, so the prefix table is unreachable for her; stories 1 and 5 ship Alt+v, Alt+e and Alt+o); never a bare Tab or arrow in the root table (a format on every keypress in every shell), and only tmux can move out of btop, which swallows every key. A panel program is told it holds the keyboard by a hook plus `send-keys`, as the corner is (`focus-events` is not ours); panels read keys with `stty -ixon icrnl` and whole escape sequences; the selected row is marked `❯`.
- The dashboard tab never trips the close-empty-tab rule while a panel lives, is never counted by Alt+0, and keeps the reader bar and its slot as any tab; it has no todo corner (it would cover the CI panel). After a resurrect restore or `tabrail-tmux restart` the page is rebuilt once, with no stray tiled pane and no second page; the other tabrail tests pass.
- Standard library only, files under 100 lines, new tmux option names listed in AGENTS.md; `README.md` is the behaviour reference and changes with this work.

## Non-goals

- A web UI or browser page, and a dashboard of the journal: spec-agent-journal's non-goal stands, so no journal panel.
- Changing the sidebar's rows, tab list or clock, or keyboard navigation of its tab list.
- Acting from the page: retrying or cancelling CI, answering or typing into an agent. A click or Enter only switches tabs.
- Starting, stopping or reconnecting a tunnel or VPN from the page, and end-to-end health probes through one.
- Further panels (todo list, group timers, disk, network), history, graphs over time, and alerts outside tmux or in the sidebar while the page is hidden.
- A Jenkins source (the line format admits one later), and other hosts: servers, clusters, Checkmk. The system panel is this VM.

## Success signal

On a throwaway tmux server with fake Claude tabs, a fake CI command and btop, one key shows agents, running CI and the VM together, the whole page works with no mouse event, the CI panel grown lists every run, a hidden page leaves no btop and polls nothing, and the sidebar, reader bar, corner and performance tests still pass. On f4l002 Lynn presses the key in the morning and sees at once which agents wait for her, which CI runs run or failed, and whether the VM is short of memory.

## Assumptions

- "Agents" are Claude Code sessions in this session's tabs (what the sidebar shows); background agents appear as the sidebar shows them (`⧉ agents`), not as rows of their own; cloud sessions are not shown. Order: waiting longest first, then done or failed oldest first (Alt+0's order), then working, then idle.
- The page is a tab named `dashboard`, listed in Default; a popup was set aside because a page left open for hours wants a tab. The CI page is the grown CI panel, not a second tab. The keys (open, focus, grow) are free ones the stories pick and README documents.
- CI: GitHub Actions through `gh` is the default source; "mine" is all runs of a configured repo list ("all running CI"). The panel shows running runs plus runs finished in the last 15 minutes, refreshed every 30 s while shown; Enter shows a run's URL. Login shells export the corporate proxy (`/etc/profile.d/proxy.sh`; github.com is CONNECT 403 there), so the source script always sets the privoxy proxy (`http://127.0.0.1:8118`) for `gh`, as `withproxy` does; `TABRAIL_CI_PROXY` overrides it (empty: leave the environment as it is), and inside the Claude Code sandbox (`CLAUDE_CODE_HOST_HTTP_PROXY_PORT` set) it leaves it alone. A tunnel that is down shows as stale rows.
- btop itself runs in the system panel (installed, 1.4.7: ~9 MiB RSS, ~4 MiB PSS, 0.6 to 1.4% of a core); its keys, size and look are its own.
- "More dashboardy" is read as: the page is the dashboardy part.
- Connections: Lynn's "jump and VPN connections" are the ssh tunnels of her config, a Host with a `DynamicForward` or `LocalForward` (about 40 of them, about a dozen running at a time, started by the desktop session, not in tmux) plus the `jump` SOCKS host; a tunnel is running when an `ssh` process names its Host as its destination (the first word that is no option and no option's value, as ssh reads it: a remote command comes after it). The egress pair is SOCKS `jump` on 5050 and privoxy on 8118, from the global option `@tabrail_egress` (default `jump:5050 privoxy:8118`; a test sets other ports). `ssh -W` ProxyJump helpers are plumbing, never rows. A VPN is an interface (`tun*`, `wg*`, `tailscale*`, `ppp*`) shown up (IFF_UP and IFF_RUNNING) or down; none is today. A row's age comes from a process of the user's own (a system privoxy reads `up` with no age). Order: the egress pair, then up and degraded by name, then down, dimmed, with a count line (`12 up, 28 down`). Refresh every 2 s while shown.

## Open Questions

1. Jenkins as a second CI source: needs its URL and where the token lives; the line format admits it, nothing is built for it.
2. Should keyboard navigation reach the sidebar's tab list too (move through tabs and groups, fold, switch)? Not specced.
3. Connections that live outside the ssh config and `/sys/class/net` (a VPN client with its own interface name, a tunnel started with plain `-L` arguments and no Host) are not seen.
