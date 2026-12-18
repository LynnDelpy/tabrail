# Dashboard layout

Sketch of the dashboard tab, not a pixel contract: panel sizes and CI glyphs are the build's choice. The
agents' state texts are the sidebar's own. The sidebar sits on the left as in every tab, the reader bar
along the bottom as in every tab, and there is no todo corner (it would cover the CI panel).

```
┌─────────┐┌ agents ─────────────────────────┐┌ CI ───────────────────────────────┐
│ ▾ Infra ││ ● waits 5m  Infra    fix renov… ││ ⟳ repo-a  PR #412  plan   3m12s │
│  …      ││ ● waits 2m  tabrail  dashboard  ││ ⟳ ris        main     tests  1m04s │
│ ▾ Dionys││ ✓ 3m        Dionysos bump tem…  ││ ✗ vahub      PR #88   audit  done  │
│  …      ││ ⚙ 2m        egov     migrate …  ││ stale 2m             +1 more       │
│         │├─────────────────────────────────┴┴───────────────────────────────────┤
│         ││ system: btop (CPU, memory, swap, processes)                          │
│         ││                                                                      │
└─────────┘└──────────────────────────────────────────────────────────────────────┘
 reader bar, 4 rows, across the full width as in every tab
```

- **Agents row:** state and time as the sidebar's status column prints them (`● waits`, `✓ 3m`, `✗ 3m`,
  `⚙ 2m`, `◇`, `⧉ agents 4m`), then the tab's group and its topic or name, cut to the panel's width.
  Order: waiting longest, done or failed oldest first, working, idle.
- **CI row:** a running mark, name, branch or PR, stage when the source has one, elapsed time (counted
  each second from the run's start, not from the last refresh); a finished run shows its result and
  stays 15 minutes. `stale 2m` marks a source's rows while its command fails or hangs: the rows stay,
  with the age of their data. `+N more` counts the rows the panel has no room for.
- **Grown (CAP-5):** the panel fills the whole page next to the sidebar (a resize, not a zoom); the agents and
  CI panels draw a back mark in their top row and take Esc to return; the CI panel grown scrolls every run.
  btop has no back mark and keeps Esc and every other key as its own. The other panels are not redrawn
  until it gives the page back.
- **Hidden page:** no panel's command runs and no btop exists; showing the page starts them, and rows
  appear with their first refresh.

## Keyboard (CAP-6)

Story 1 ships Alt+v (open and back) and Alt+e (focus), story 5 Alt+o (grow): root Alt keys guarded by `#{@dash}`,
since Lynn's prefix is `None`; README lists the keys that ship.

| Where | Key | Does |
|-------|-----|------|
| any tab | open key (Alt+v) | opens the dashboard with the keyboard in the agents panel; in the dashboard, goes back to the tab left |
| dashboard, any panel (btop too) | focus key (Alt+e, guarded by `#{@dash}`) | next panel: agents, CI, connections, system, agents |
| agents, CI, connections | `j` `k` or `↓` `↑` | moves the `❯` row |
| agents | `Enter` | shows that row's tab |
| CI | `Enter`, or a second click on the selected row | opens the run in place: its stages, its URL on the panel's last row (`Esc` or `←` back) |
| connections | `Enter` | shows the row's details on the panel's last row(s), and a session's tab |
| any panel (btop too) | grow key (Alt+o) | the panel fills the page; again gives it back |
| agents, CI, connections, grown | `Esc`, or a click on the top row | gives the page back (btop keeps Esc; its ways back are Alt+o, Alt+e, a tab switch) |

Only tmux can move the keyboard out of btop (it swallows every key), so the focus and grow keys are tmux
bindings. A panel is told it holds the keyboard by a hook and `send-keys`, as a corner is.

## Connections panel (CAP-7, added by story 6)

Story 6 adds the fourth panel and extends the focus order to agents, CI, connections, system. btop gets 80
columns or 55% of the page, connections keeps 24; a page under about 105 columns (a window of about 132) gives btop
what is left and it prints its own "too small" line. Names below are synthetic; the panel shows the real ones read at runtime.

```
┌ agents ──────────────┐┌ CI ────────────────────┐
│ …                    ││ …                      │
├ connections  12 up 28 down ┬ system: btop ──────┤
│ ▲ jump     :5050  up 6d    │                    │
│ ▲ privoxy  :8118  up 6d    │ (CPU, memory, …)   │
│ ▲ tun-a    :5051  up 19m   │                    │
│ ◐ tun-b    :13390 degraded │                    │
│ ▲ ssh hop-1 session  2h    │                    │
│ ▼ tun-c    down            │                    │
└────────────────────────────┴────────────────────┘
 Enter on tun-b: via hop-1 · :13390 → localhost:3389 not bound · pid 4242 · 19m
```

- **Row:** a state mark (`▲` up, `◐` degraded, `▼` down; red when the egress pair is down), the name, its
  main port, state and age counted each second from the process start. Kinds: egress pair (pinned first),
  tunnel or jump host of the ssh config, VPN interface, interactive session (its tab when a tmux pane is an
  ancestor). Marks and columns are the build's choice.
- **Details (Enter):** hop chain from `ProxyJump`, each forward with its port bound or not, pid, age, and the
  tab; on the panel's last row, or the rows above it when the panel is too narrow for one (wrapped at the dots). For a session Enter goes to its tab, as in the agents panel.
- **Order:** the egress pair, then up and degraded by name, then down, dimmed; the count line in the title.

## Release 2026-12-18: five panels, arrows, control, the pinned row

Names below are synthetic. Panel sizes, marks and columns are the build's choice; the order and what a row says are the contract.

```
sidebar      page
┌──────────┐┌ agents ──────────┐┌ CI ─────────────────┐┌ git  3 PRs · 1 to review · 2 dirty ┐
│ ▦ dashbo…││ …                ││ …                   ││ ◉ review  repo-a  #412 add retry  2d│
│ ▾ Infra  ││                  ││                     ││ ✗ failing repo-b  #88  bump tem… 5h │
│  …       ││                  ││                     ││ ✓ approved repo-a #409 docs      1d │
│          │├ connections  12 up 28 down ┬ system: btop ─────────────────────────────────────┤
│          ││ ▲ jump   :5050  up 6d      │ (CPU, memory, …)                                  │
│          ││ ▼ tun-c  down              │                                                   │
│          ││ stop tun-a? y/n            │                                                   │
└──────────┘└────────────────────────────┴───────────────────────────────────────────────────┘
```

- **Order and layout:** top row agents, CI, git; bottom row connections, system. Focus order (Alt+e, the menu's next panel): agents, CI, git, connections, system. A dashboard that is already open with four panels keeps its four until closed and reopened. At 231 columns the top panels are about a third of the page each; with a window of 160 columns about 43 columns each.
- **Git panel title:** `git` and the counts the source sends (`3 PRs · 1 to review · 2 dirty`).
- **Git rows, in this order:** pull requests that wait for Lynn's review (longest first), then her own with failing CI, with changes requested, approved, pending, open, draft (each oldest first); then local repos: dirty, ahead, behind, diverged (oldest commit first). A pull request row: state mark, state word, repo, `#number title`, age. A repo row: state mark, state word, repo, branch, the note (`3 changed, 2 ahead`). Enter: a pull request's URL or a repo's path on the last row, until the next move. `stale 2m` on the last row as in CI.
- **Pinned row (CAP-11):** the dashboard is the first row of the sidebar, above every group, with its own glyph and colour (here `▦`), no program mark, no group; it is the current-tab colour when shown. Nothing can be dropped on it, it cannot be dragged, its right-click menu offers Close.

### Keys added (CAP-8, CAP-9)

| Where | Key | Does |
|-------|-----|------|
| agents, CI, git, connections | `→` `←` | the keyboard goes to the panel beside this one in its row (none at the row's end) |
| same | `↓` on the last row, `↑` on the first row (arrow keys only, not `j` `k` or the wheel) | the keyboard goes to the panel below or above; with no row, at once |
| any panel, grown | arrows | the panel's own (a grown panel has no neighbour) |
| btop | arrows | btop's own; `Alt+e`, the Ctrl+Space menu's `n` or a click leave it |
| connections, on a down tunnel or the jump host | `u` | runs the control command `up NAME`; the last row shows `starting NAME…`, then its message |
| connections, on an up or degraded tunnel or the jump host | `d` | the last row asks `stop NAME? y/n` (for the egress pair's ssh host: `stop NAME? all egress leaves through it, y/n`); `y` runs `down NAME`; Esc or any other key cancels |
| connections, on privoxy, a VPN interface, a session | `u` `d` | the last row says why nothing happens |

The control command: `@tabrail_conn_ctl` names it; it is called `CMD up NAME` or `CMD down NAME` with NAME the ssh config's host word, prints its message as its last line on stdout and exits 0 when it did what was asked. Only one runs at a time; a second `u` or `d` while it runs says so.

### The CI panel opened in place (CAP-12, CAP-13), added the same day

No full screen: the run replaces the list inside the panel, which keeps its size. Names are synthetic.

```
┌ CI ───────────────────────────────┐   click or Enter        ┌ CI  repo-a  main  CI/CD ──────────┐
│ ⟳ repo-a  main   CI/CD   15m01s   │  ─────────────────▶     │ ✓ checkout          12s           │
│ ⟳ repo-b  main   tests   16m38s   │                         │ ✓ build image     3m40s           │
│ ✓ repo-a  2026.9 build   passed   │   Esc / ← back          │ ⟳ unit tests      4m02s  ◀ now    │
│ ✗ repo-c  main   audit   failed   │  ◀─────────────────     │ · deploy                          │
│                                   │                         │ https://ci.example/repo-a/runs/1  │
└───────────────────────────────────┘                         └───────────────────────────────────┘
```

| Where | Key | Does |
|-------|-----|------|
| CI panel, git panel | click on a row | selects it and gives the panel the keyboard; nothing is resized (no press grows a panel any more) |
| CI panel | second click on the row, or Enter | opens the run: its stages, one row each (state, time, the running one marked), the run's line on top, its URL on the last row; refreshed every 5 s while it runs |
| an open run | `l` | the log's last 40 lines, refreshed while it runs; `l` or Esc back to the stages |
| an open run | Esc or `←` | back to the stages, then the list, with the selection kept |
| CI panel, a finished run (list or open) | `r` | runs `CMD rerun URL`; the last row shows `restarting NAME…`, then the message |
| CI panel, a running or queued run | `c` | asks `stop NAME? y/n` on the last row; `y` runs `CMD cancel URL`; any other key cancels |
| any panel | grow key (Alt+o), menu `z` | the only ways to grow a panel; Esc, the key or the back mark give the page back |

`@tabrail_ci_ctl` names the control command: `CMD rerun URL` and `CMD cancel URL` print their message on the last line and exit 0 when done; `CMD detail URL` prints one line per stage (`name<TAB>state<TAB>seconds`, state as the CI line format's, `running` marks the current one); `CMD log URL` prints the log's last lines. Without it the panel still opens a run and shows what the source gave.
