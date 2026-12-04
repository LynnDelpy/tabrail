# Corner layout

Top-right corner of every tab, over the work pane. No border, the terminal's own background, dim
text; the level marker and the tag the only accents. Markers: `!` high, blank normal, `↓` low.

## Small (CAP-1)

The open items sorted by level, then age (oldest first within a level), the first 3, then a count of
the rest. Text is cut before the tag; the tag is never cut.

```
work pane …                         ! harbor robot token     infra
$ cargo build                         groups.conf uncomm…  vmConfig
   Compiling tabrail                ↓ rename Datenanlyse   tabrail
                                      +4 more
```

## Grown (CAP-2, CAP-3, CAP-5)

After a click into the corner: the whole list, the selected item marked `❯`, its detail and origin
under it while Enter has it open, the keys on the last row. Taller than its room, it scrolls with the
selection.

```
  ! harbor robot token expires 12.12.            infra
❯   groups.conf uncommitted                   vmConfig
      tabrail session 5a4b8896 · 2026-12-03 14:02
      3 unpushed lines; vmConfig changes go through a PR
  ↓ rename Datenanlyse group                   tabrail
  ↓ drag test flaky under load                 tabrail
  a add  e edit  x done  d delete  1 2 3 level  esc
```

- `a` and `e` open a one-line field in the corner (Enter keeps, Esc drops); a new item of Lynn's is
  normal, tagged with the current tab's group.
- Right-click on an item: a menu with Edit…, High, Normal, Low, Done, Delete, Show detail; `+` on the
  keys row adds.
- A click back into the work pane, or Esc, shrinks the corner to its small form.
