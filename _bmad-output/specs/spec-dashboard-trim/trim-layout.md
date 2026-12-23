# Dashboard trim: layout and the open run's legend

Sketch, not a pixel contract: the order, what is there and the rules below are the contract. Names are synthetic.

## The page without btop

```
┌ agents ─────────┐┌ CI ───────────────────┐┌ git  3 PRs · 1 to review ┐
│ …               ││ …                     ││ …                        │
├ connections  12 up 28 down ────────────┬ backup  1 failed · 2 ok ─────┤
│ ▲ jump   :5050  up 6d                  │ ✗ backup-a  failed  5h  daily, 41 hosts │
│ ▼ tun-c  down                          │ ✓ backup-c  ok      9h  …   │
└────────────────────────────────────────┴──────────────────────────────┘
```

- Top row as before (agents, CI, git). Bottom row: connections and backup side by side, half the page width each; connections 24 columns at least, backup 30 at least (24 where the page is narrower, as now); 35% of the page's rows, the top row never under 8 (the old floors stay).
- Alt+e (focus order): agents, CI, git, connections, backup. `←` and `→` in the bottom row go to the neighbour, `↑` and `↓` as before by geometry.

## The backup panel (CAP-4)

```
list                                           page (Enter on prod k8up)
┌ backup  1 failed · 2 late · 17 ok ┐          ┌ prod k8up: 2 late, 1 failed ┐
│ ✗ prod k8up     failed  5 paths   │  Enter   │ ✗ ns-a/data  failed  3h  backup job x failed │
│ ◔ test solr     late    3 colls   │  ────>   │ ◔ ns-b/data  late   40h  no success for 40 h │
│ ✓ prod cnpg     ok      2 clus    │  ← back  │ ◔ ns-c/logs  late   41h  no success for 41 h │
│ ✓ prod solr     ok      3 colls   │          │ last row: note, URL, then ← back             │
└───────────────────────────────────┘          └──────────────────────────────────────────────┘
```

The list is the `backup` rows only (as many as environments times kinds), ordered failed, late, running, ok, oldest first. The page lists the `item` rows whose `ref` is that row's id in the same order. `Enter` on an item shows its note and URL on the last row; `←` or Esc is back with the selection kept; a row with no items shows its note and URL on Enter as before. A hint on the list's last row, `Enter: the N problems`, while the selection has items and nothing else wants that row.

## The open CI run (CAP-2)

```
✓ repo-a  #12 passed  3m ago           the run's line, as now
  build       ✓   42s                  stages (or `l`: the log's end)
  test        ✓  1m20s
  l log  r restart  ← back              the legend: dim, one row
https://ci.example/repo-a/12            the URL row, as now (and its tags)
```

Legend by state (keys that do nothing are not named): running or queued with a command: `l log  c stop  ← back`; over with a command: `r restart` instead of `c stop`; in the log view `l stages`; no `@tabrail_ci_ctl`: `← back`; a run gone from the list names only the keys that still act (read `src/ci/open/keys.rs`). A panel too short for stages and legend drops the legend first.
