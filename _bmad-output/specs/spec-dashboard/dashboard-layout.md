# Dashboard layout

Sketch of the dashboard tab, not a pixel contract: panel sizes and CI glyphs are the build's choice. The
agents' state texts are the sidebar's own. The sidebar sits on the left as in every tab, the reader bar
along the bottom as in every tab, and there is no todo corner (it would cover the CI panel).

```
┌─────────┐┌ agents ─────────────────────────┐┌ CI ───────────────────────────────┐
│ ▾ Infra ││ ● waits 5m  Infra    fix renov… ││ ⟳ k8s.infra  PR #412  plan   3m12s │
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
- **Grown (CAP-5):** the clicked panel fills the whole page next to the sidebar, with a back mark in its
  top row and Esc to return; the CI panel grown scrolls every run. The other panels are not redrawn
  until it gives the page back.
- **Hidden page:** no panel's command runs and no btop exists; showing the page starts them, and rows
  appear with their first refresh.
