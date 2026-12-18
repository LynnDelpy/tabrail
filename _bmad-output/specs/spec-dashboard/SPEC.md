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
- **CAP-8**
  - **intent:** The arrow keys move the keyboard between the panels as they sit on the page, so the whole page is walked with the arrows alone; btop, which swallows every key, is entered by them and left by the focus key.
  - **success:** With the keyboard in the agents, CI, git or connections panel and no mouse event: `→` and `←` move it to the panel beside it in its row, `↓` on the last row and `↑` on the first row (the arrow keys only, not `j`/`k` or the wheel) to the panel below or above, nothing happens at the page's edge or while the panel is grown; a panel that is closed is skipped, the sidebar and the reader bar never get the keyboard; `→` from the connections panel enters btop; every move tells the panels (`ESC [ I`, `ESC [ O`) and leaves their state alone.
- **CAP-9**
  - **intent:** The connections panel takes a tunnel, or the jump host, up or down from the keyboard; one external command that the user configures does the work.
  - **success:** With a fake control command named by `@tabrail_conn_ctl`, stand-in `ssh` processes and a fake ssh config, all synthetic: `u` on a down tunnel runs the command once as `up NAME` and the panel shows its message on the last row while the row turns up by the next scan; `d` on an up tunnel asks `stop NAME? y/n` and runs `down NAME` only after `y` (Esc or any other key cancels), and for the egress pair's ssh host says what leaves through it; a row that is no ssh host (privoxy, a VPN interface, a session) says so and runs nothing; no option says how to set it; a command that fails shows the last line it printed; one command at a time; a process the command detaches survives the time limit, the page being hidden and the panel; with the page hidden nothing starts.
- **CAP-10**
  - **intent:** A fifth panel lists the open git work: pull requests that wait for Lynn or that she waits on, with CI and review state, and the local repos with uncommitted or unpushed work, with a few counts in its title.
  - **success:** With a fake source command (`@tabrail_git`) printing three pull requests (one waits for her review, one has failing CI, one is approved), two repos (one dirty, one ahead) and two counts, all synthetic: five rows in the order of dashboard-layout.md, the counts in the title, ages counting each second; a failing or hanging command leaves its rows with a `stale` age mark while the other panels update; Enter shows a pull request's URL or a repo's path on the last row; the panel grown scrolls every row; a hidden page runs nothing and kills a running command; the focus order is agents, CI, git, connections, system; a dashboard that is already open with four panels keeps its four.
- **CAP-11**
  - **intent:** The dashboard is no terminal tab in a group: the sidebar draws it as its own row, pinned above the groups.
  - **success:** With a dashboard and tabs in groups, the sidebar draws one dashboard row first, above every group, with a glyph and colour no tab row has and no program mark; it belongs to no group (not Default, not counted by a header or its fold); Enter-equivalents (a click) switch to it; dragging it does nothing and no tab drops onto it; its menu offers Close only; a tab that is merely called `dashboard` still draws as a tab; with no dashboard there is no row.

## Constraints

- Nothing is added to a tab switch, and spec-performance's figures at 75 tabs get no worse (switch at most 50 ms; the hook's 10 ms and the 1.5x switch ratio are already missed on main and are spec-memory story 8's, not this work's). One instance per session, never per tab, with no tmux control client of its own (the session's hub holds the one); spec-memory's budgets hold (52 MiB tabrail, 25 MiB corners, the VM has 1.4 GiB free and no swap).
- Only the page shown works: a hidden page polls nothing and runs no btop or CI command (README Fast).
- Std-only Rust has no TLS: CI data comes through an external command the user configures. tabrail ships the panel and a source-agnostic line format; the default source, a `gh` script with the repo list and the proxy default, is machine-specific and lives in `~/Dev/vmConfig` beside `journal-reader/start`. A slow or failing command marks its own rows stale with their age; it never blanks or stalls another panel or the page.
- Tests drive the CI panel with a fake CI command, as the chat test fakes `claude`. No test or build contacts a real CI, `gh` or a company service (Lynn's rule), and tests run on throwaway tmux servers (AGENTS.md).
- A CI source's credentials stay in its own tool (`gh auth`, netrc): never in a tabrail file, the repo, the journal or on screen.
- The connections panel only observes, locally: processes from `/proc` (cmdline, ppid, fds), bound ports from `/proc/net/tcp`, VPN interfaces from `/sys/class/net`, the catalog from `~/.ssh/config` read as text. It never runs `ssh` (not even `ssh -G`, which runs `Match exec`), never connects, probes or does a SOCKS handshake, forks no `ps` or `ss` per tick, and works only while the page is shown. What it does beyond observing is CAP-9 and only on a key: it runs the user's control command (`@tabrail_conn_ctl`) with the verb and the host name as arguments, never joined into a shell string, one at a time, under a time limit, in a session of its own that neither a hidden page nor the panel's exit kills (the command detaches what it starts, so a time limit never kills a tunnel). tabrail itself still never runs `ssh`; state stays what `/proc` shows, never what the command printed; a test never runs a real one. Up means a process holds the connection and its ports are bound, not that traffic flows. It shows names, ports, hops and ages, never command lines, key paths or tokens.
- The repo is public: no real host, customer, internal address or repo name in spec, tests, fixtures, README, CHANGELOG or PR text; synthetic ones (`tun-a`, `hop-1`, `10.9.0.1`, `repo-a`). Real names appear only at runtime on Lynn's screen.
- The agents panel reads the Claude state the sidebar reads and writes none (no `@claude*` option, no new hook); for one tab it never disagrees with the sidebar, session-record corrections and the 3 s hold included.
- Keyboard design: opening the page and moving between panels are tmux bindings on unbound root `M-` keys, guarded by `#{@dash}` (Lynn's prefix is `None`, so the prefix table is unreachable for her; stories 1 and 5 ship Alt+v, Alt+e and Alt+o); never a bare Tab or arrow in the root table (a format on every keypress in every shell), and only tmux can move out of btop, which swallows every key. A panel program is told it holds the keyboard by a hook plus `send-keys`, as the corner is (`focus-events` is not ours); panels read keys with `stty -ixon icrnl` and whole escape sequences; the selected row is marked `❯`. Arrows (CAP-8) are read by the panels themselves and never bound in the root table; btop keeps its arrows, so only the focus key (Alt+e), the Ctrl+Space menu or a click leave it.
- The dashboard tab never trips the close-empty-tab rule while a panel lives, is never counted by Alt+0, and keeps the reader bar and its slot as any tab; it has no todo corner (it would cover the CI panel). After a resurrect restore or `tabrail-tmux restart` the page is rebuilt once, with no stray tiled pane and no second page; the other tabrail tests pass.
- The git panel reads one source command like the CI panel and its stale rules (the same hide-and-kill, never another panel's stall); the default source makes at most one `gh` call per refresh (a GraphQL search, 120 s by default), never `git fetch`, and shares the CI source's credential rule. Nothing in a build or test contacts GitHub: a stub `gh` and fake git trees only.
- The pinned row (CAP-11) is the sidebar's one row for the dashboard: no change to group counts, folds, drags or the tab menu of any other row, nothing per tab switch beyond one more field in the window query; the window keeps its `@group Default` so groups-keep and a resurrect restore are untouched.
- Standard library only, files under 100 lines, new tmux option names listed in AGENTS.md; `README.md` is the behaviour reference and changes with this work.

## Non-goals

- A web UI or browser page, and a dashboard of the journal: spec-agent-journal's non-goal stands, so no journal panel.
- Changing the sidebar's rows, tab list or clock (the dashboard's own pinned row, CAP-11, excepted); keyboard navigation of its tab list is `spec-sidebar-keys`.
- Acting from the page on agents, CI or git: retrying or cancelling CI, answering or typing into an agent, merging, reviewing, pushing, pulling or fetching. A click or Enter only switches tabs or shows a URL. The connections panel is the one exception (CAP-9).
- Starting or stopping a VPN interface or privoxy, reconnecting an interactive session, starting a tunnel that needs a password or a prompt (it reports that a shell has to do it), and end-to-end health probes through one.
- Further panels (todo list, group timers, disk, network), history, graphs over time, and alerts outside tmux or in the sidebar while the page is hidden.
- A Jenkins source (the line format admits one later), GitLab or another forge in the git panel, and other hosts: servers, clusters, Checkmk. The system panel is this VM.

## Success signal

On a throwaway tmux server with fake Claude tabs, a fake CI command and btop, one key shows agents, running CI and the VM together, the whole page works with no mouse event, the CI panel grown lists every run, a hidden page leaves no btop and polls nothing, and the sidebar, reader bar, corner and performance tests still pass. On f4l002 Lynn presses the key in the morning and sees at once which agents wait for her, which CI runs run or failed, and whether the VM is short of memory.

## Assumptions

- "Agents" are Claude Code sessions in this session's tabs (what the sidebar shows); background agents appear as the sidebar shows them (`⧉ agents`), not as rows of their own; cloud sessions are not shown. Order: waiting longest first, then done or failed oldest first (Alt+0's order), then working, then idle.
- The page is a tab named `dashboard`, listed in Default; a popup was set aside because a page left open for hours wants a tab. The CI page is the grown CI panel, not a second tab. The keys (open, focus, grow) are free ones the stories pick and README documents.
- CI: GitHub Actions through `gh` is the default source; "mine" is all runs of a configured repo list ("all running CI"). The panel shows running runs plus runs finished in the last 15 minutes, refreshed every 30 s while shown; Enter shows a run's URL. Login shells export the corporate proxy (`/etc/profile.d/proxy.sh`; github.com is CONNECT 403 there), so the source script always sets the privoxy proxy (`http://127.0.0.1:8118`) for `gh`, as `withproxy` does; `TABRAIL_CI_PROXY` overrides it (empty: leave the environment as it is), and inside the Claude Code sandbox (`CLAUDE_CODE_HOST_HTTP_PROXY_PORT` set) it leaves it alone. A tunnel that is down shows as stale rows.
- btop itself runs in the system panel (installed, 1.4.7: ~9 MiB RSS, ~4 MiB PSS, 0.6 to 1.4% of a core); its keys, size and look are its own.
- "More dashboardy" is read as: the page is the dashboardy part.
- Connections: Lynn's "jump and VPN connections" are the ssh tunnels of her config, a Host with a `DynamicForward` or `LocalForward` (about 40 of them, about a dozen running at a time, started by the desktop session, not in tmux) plus the `jump` SOCKS host; a tunnel is running when an `ssh` process names its Host as its destination (the first word that is no option and no option's value, as ssh reads it: a remote command comes after it). The egress pair is SOCKS `jump` on 5050 and privoxy on 8118, from the global option `@tabrail_egress` (default `jump:5050 privoxy:8118`; a test sets other ports). `ssh -W` ProxyJump helpers are plumbing, never rows. A VPN is an interface (`tun*`, `wg*`, `tailscale*`, `ppp*`) shown up (IFF_UP and IFF_RUNNING) or down; none is today. A row's age comes from a process of the user's own (a system privoxy reads `up` with no age). Order: the egress pair, then up and degraded by name, then down, dimmed, with a count line (`12 up, 28 down`). Refresh every 2 s while shown.
- Control (CAP-9, added 2026-12-18 on Lynn's word): the control command is `~/Dev/vmConfig`'s wrapper over her `tun` script (`tun start|stop NAME` for the `tun-*` hosts) and the jump host's `ssh -N`, named by `@tabrail_conn_ctl` and called `CMD up|down NAME`; its last stdout line is the message, its exit status the verdict. Taking `down` always asks (`d`, then `y`); privoxy is a system service and has no `d` or `u`. Starting runs with no tty and no askpass, so a host that needs a password reports "run `tun NAME` in a shell". The page's other panels never wait for it.
- Git (CAP-10): "git things" are open pull requests of Lynn's (authored, or review requested of her) across GitHub with their CI and review state, and every repo directly under `~/Dev` that has uncommitted, unpushed, ahead or behind work (from the last fetch, never fetching); the counts (`3 PRs · 1 to review · 2 dirty`) sit in the panel's title. Refresh 120 s while shown (`@tabrail_git_every`). The panel is the fifth: top row agents, CI, git; bottom row connections, system.
- Arrows (CAP-8): "the panel beside it" is by where panels sit on the page, not by a fixed list, so a closed panel or a fifth one needs no change; `↑` and `↓` cross to the next row only from the first or last row of a panel, as a cursor over the whole page.

## Open Questions

1. Jenkins as a second CI source: needs its URL and where the token lives; the line format admits it, nothing is built for it.
2. Keyboard navigation of the sidebar's tab list: `spec-sidebar-keys` (2026-12-18).
3. Connections that live outside the ssh config and `/sys/class/net` (a VPN client with its own interface name, a tunnel started with plain `-L` arguments and no Host) are not seen.
4. A tunnel that needs a password cannot start from the page (no tty); a popup with a tty is possible later.
5. The git panel's source lists pull requests of GitHub only; a second forge or Jenkins needs its own source and says how its rows read.
