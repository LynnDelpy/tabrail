# Backup panel layout and line format

Sketch, not a pixel contract: marks and column widths are the build's choice; the order and what a row says are the contract.
Names and times are synthetic.

```
┌ agents ──────────┐┌ CI ─────────────────┐┌ git  3 PRs · 1 to review ┐
│ …                ││ …                   ││ …                        │
├ connections  12 up 28 down ┬ backup  1 failed · 2 ok ┬ system: btop ─┤
│ ▲ jump   :5050  up 6d      │ ✗ backup-a  failed  5h  │ (CPU, memory, │
│ ▲ tun-a  :5051  up 19m     │ ⟳ backup-b  running 2m  │  …)           │
│ ▼ tun-c  down              │ ✓ backup-c  ok      9h  │               │
└────────────────────────────┴─────────────────────────┴───────────────┘
 Enter on backup-a: 2 of 41 hosts failed · https://boards.example/backup-a
```

## Line format

One line per row, tab-separated: `kind id name ref state since [url [note]]`.

| kind | name | ref | state | since | url, note |
|------|------|-----|-------|-------|-----------|
| `backup` | the backup (`backup-a`) | what it covers (`daily, 41 hosts`) | `failed`, `late`, `running`, `ok` | epoch the last run ended; a running one: started | a log or board shown on Enter; free text (`2 of 41 hosts failed`) |
| `stat` | a label (`failed`; the id repeats it) | a value (`1`) | empty | empty | empty |

The title shows the stats as `value label` in the source's order (`1 failed · 2 ok`). Rows: failed, late, running, ok; each oldest first. The age counts each second from `since`. Enter puts the note, then the URL, on the panel's last row until the next move.

Example, as the fake source prints it (fields shown with `|` for the tabs; a `stat` line still has its six fields):

```
backup|a1|backup-a|daily, 41 hosts|failed|1766300000|https://boards.example/backup-a|2 of 41 hosts failed
backup|b1|backup-b|weekly, 3 hosts|running|1766319000
backup|c1|backup-c|daily, 12 hosts|ok|1766290000
stat|failed|failed|1||
stat|ok|ok|1||
```

## Bottom row

Connections, backup, system left to right. Focus order (Alt+e, the menu's next panel): agents, CI, git, connections, backup, system. `←` and `→` go to the panel beside it in its row. A dashboard open with five panels keeps them until it is closed and opened again.
