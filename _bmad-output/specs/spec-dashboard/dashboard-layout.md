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
| CI | `Enter` | shows the run's URL on the panel's last row |
| connections | `Enter` | shows the row's details on the panel's last row(s), and a session's tab |
| any panel (btop too) | grow key (Alt+o) | the panel fills the page; again gives it back |
| agents, CI, connections, grown | `Esc`, or a click on the top row | gives the page back (btop keeps Esc; its ways back are Alt+o, Alt+e, a press into another panel's strip, a tab switch) |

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
