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

Vision and pain for the one user of ~75 tabs and many Claude Code sessions: what is going on is spread over tabs. The sidebar shows one row per tab, so "which agents wait for me", "what CI is running, what failed" and "is the VM out of memory" mean visiting tabs, a CI page and a btop tab. Lynn wants one page to look at, with all agents, all running CI and a btop on it, driven from the keyboard alone if she likes, and the tool to feel more like a dashboard.

## Capabilities

- **CAP-1**
  - **intent:** One key from any tab opens the dashboard, a page of panels (agents, CI, system) in a tab of its own; the same key goes back to the tab left.
  - **success:** On a throwaway server, the key in tab 3 shows the dashboard tab with the three panels of dashboard-layout.md; the key again shows tab 3; pressed ten times it never makes a second dashboard in the session.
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
  - **success:** With 40 fake CI runs the small panel shows what its rows hold and `+N more`; clicked, it fills the page and scrolls through all 40; Esc or a click on the page's back mark restores the layout with the other panels' state unchanged and no pane outside the dashboard tab resized.
- **CAP-6**
  - **intent:** Everything on the page works from the keyboard alone: opening and leaving it, moving the keyboard between panels (btop's too), selecting rows, going to an agent's tab, showing a run's URL, growing a panel and giving it back.
  - **success:** On a throwaway server with no mouse event sent: the open key shows the page with the keyboard in the agents panel; the focus key moves it to the CI panel, the system panel, the agents panel again, and out of a running btop; `j`/`k` or the arrows move the `❯` row in the agents and CI panels; Enter in the agents panel shows that row's tab, in the CI panel shows the run's URL; the grow key makes the focused panel fill the page, Esc or the grow key gives it back; the open key returns to the tab left.

## Constraints

- Nothing is added to a tab switch, and spec-performance holds at 75 tabs (switch at most 50 ms, hook at most 10 ms). One instance per session, never per tab, with no tmux control client of its own (the session's hub holds the one); spec-memory's budgets hold (52 MiB tabrail, 25 MiB corners, the VM has 1.4 GiB free and no swap).
- Only the page shown works: a hidden page polls nothing and runs no btop or CI command (README Fast).
- Std-only Rust has no TLS: CI data comes through an external command the user configures. tabrail ships the panel and a source-agnostic line format; the default source, a `gh` script with the repo list and the proxy default, is machine-specific and lives in `~/Dev/vmConfig` beside `journal-reader/start`. A slow or failing command marks its own rows stale with their age; it never blanks or stalls another panel or the page.
- Tests drive the CI panel with a fake CI command, as the chat test fakes `claude`. No test or build contacts a real CI, `gh` or a company service (Lynn's rule), and tests run on throwaway tmux servers (AGENTS.md).
- A CI source's credentials stay in its own tool (`gh auth`, netrc): never in a tabrail file, the repo, the journal or on screen.
- The agents panel reads the Claude state the sidebar reads and writes none (no `@claude*` option, no new hook); for one tab it never disagrees with the sidebar, session-record corrections and the 3 s hold included.
- Keyboard design: moving between panels is a tmux binding in the prefix table or an unbound `M-` key, guarded by `#{@dash}`; never a bare Tab or arrow in the root table (a format on every keypress in every shell), and only tmux can move out of btop, which swallows every key. A panel program is told it holds the keyboard by a hook plus `send-keys`, as the corner is (`focus-events` is not ours); panels read keys with `stty -ixon icrnl` and whole escape sequences; the selected row is marked `❯`.
- The dashboard tab never trips the close-empty-tab rule while a panel lives, is never counted by Alt+0, and keeps the reader bar and its slot as any tab; it has no todo corner (it would cover the CI panel). After a resurrect restore or `tabrail-tmux restart` the page is rebuilt once, with no stray tiled pane and no second page; the other tabrail tests pass.
- Standard library only, files under 100 lines, new tmux option names listed in AGENTS.md; `README.md` is the behaviour reference and changes with this work.

## Non-goals

- A web UI or browser page, and a dashboard of the journal: spec-agent-journal's non-goal stands, so no journal panel.
- Changing the sidebar's rows, tab list or clock, or keyboard navigation of its tab list.
- Acting from the page: retrying or cancelling CI, answering or typing into an agent. A click or Enter only switches tabs.
- Further panels (todo list, group timers, disk, network), history, graphs over time, and alerts outside tmux or in the sidebar while the page is hidden.
- A Jenkins source (the line format admits one later), and other hosts: servers, clusters, Checkmk. The system panel is this VM.

## Success signal

On a throwaway tmux server with fake Claude tabs, a fake CI command and btop, one key shows agents, running CI and the VM together, the whole page works with no mouse event, the CI panel grown lists every run, a hidden page leaves no btop and polls nothing, and the sidebar, reader bar, corner and performance tests still pass. On f4l002 Lynn presses the key in the morning and sees at once which agents wait for her, which CI runs run or failed, and whether the VM is short of memory.

## Assumptions

- "Agents" are Claude Code sessions in this session's tabs (what the sidebar shows); background agents appear as the sidebar shows them (`⧉ agents`), not as rows of their own; cloud sessions are not shown. Order: waiting longest first, then done or failed oldest first (Alt+0's order), then working, then idle.
- The page is a tab named `dashboard`, listed in Default; a popup was set aside because a page left open for hours wants a tab. The CI page is the grown CI panel, not a second tab. The keys (open, focus, grow) are free ones the stories pick and README documents.
- CI: GitHub Actions through `gh` is the default source; "mine" is all runs of a configured repo list ("all running CI"). The panel shows running runs plus runs finished in the last 15 minutes, refreshed every 30 s while shown; Enter shows a run's URL. Login shells export the corporate proxy (`/etc/profile.d/proxy.sh`: fabaproxylnz, where github.com is CONNECT 403), so the source script always sets the privoxy proxy (`http://127.0.0.1:8118`) for `gh`, as `withproxy` does; `TABRAIL_CI_PROXY` overrides it (empty: leave the environment as it is), and inside the Claude Code sandbox (`CLAUDE_CODE_HOST_HTTP_PROXY_PORT` set) it leaves it alone. A tunnel that is down shows as stale rows.
- btop itself runs in the system panel (installed, 1.4.7: ~9 MiB RSS, ~4 MiB PSS, 0.6 to 1.4% of a core); its keys, size and look are its own.
- "More dashboardy" is read as: the page is the dashboardy part.

## Open Questions

1. Jenkins as a second CI source: needs its URL and where the token lives; the line format admits it, nothing is built for it.
2. Should keyboard navigation reach the sidebar's tab list too (move through tabs and groups, fold, switch)? Not specced.
