# Tree layout and the drag ghost

Rendered on the user's live tree (`~/Dev/vmConfig/tabrail-groups.conf`: Kunden holds EDK … St.Gallen,
Köniz holds New and Bern), Köniz and Bern unfolded. Width 32. Ticks, times and `▷ +` as today.

## Guides (CAP-1)

```
▾ Kunden                     ▷ +
├ ▾ EDK                      ▷ +
│    Egov-suite-toolbox se… ✓
│    ~                      ✓
├ ▾ ville-fr                 ▷ +
│    Errno 28 No space … ✓ 1m45s
├ ▸ Winterthur ⏸ 31m  1 tab   +
├ ▸ Biel  1 tab              ▷ +
├ ▾ Köniz                    ▷ +
│ │  ~                      ✓
│ ├ ▸ New  1 tab             ▷ +
│ └ ▾ Bern                   ▷ +
│      ~                    ✓
└ ▸ St.Gallen  7 tabs        ▷ +
```

- Two columns per level. A group at depth d ≥ 1 has its fold arrow at column 2d; its own connector
  (`├` not its parent's last shown subgroup, `└` the last) sits in column 2(d-1), under its parent's
  arrow.
- Columns of the levels above carry `│` while that level's group still has a shown subgroup further
  down, else blank. A group's own tab rows carry `│` under its arrow only when shown subgroups follow
  them (Köniz's `~`).
- A tab row keeps today's shape after the guides: a blank or `❯`, a space, the label; its `❯` one
  column right of its group's arrow.
- Each guide character has the hue of the group whose children it connects (column 0: Kunden's olive,
  column 2 under Köniz: Köniz's tint), bright enough to stand out on the sidebar background.
- Guide columns sit on the sidebar background; a subgroup's tint band starts at its fold arrow.
- Top-level groups without subgroups, and their tab rows, look exactly as today.

## Ghost (CAP-2, CAP-3)

Biel dragged, the pointer on the row right under Winterthur. The ghost is the dragged row in reverse
video, folded to its header for a group; Biel's own row is gone while the drag lasts.

Pointer at column ≥ 4 (Winterthur's child level): into Winterthur, its header lit.

```
├ ▸ Winterthur ⏸ 31m  1 tab   +   ← lit
│ └ ▸ Biel  1 tab                 ← ghost
├ ▾ Köniz                    ▷ +
```

Pointer at column 2 or 3, or left of it: Kunden's level, after Winterthur. No header lit but Kunden's.

```
├ ▸ Winterthur ⏸ 31m  1 tab   +
├ ▸ Biel  1 tab                   ← ghost
├ ▾ Köniz                    ▷ +
```

On the last row of Kunden's tree (St.Gallen) the levels run from St.Gallen's child level out to top
level: pointer at column 0 or 1 puts Biel after Kunden's whole tree at top level.

## Which levels a row offers

The ghost row sits between the row above it and the row below it (both in the list without the
dragged item).

- Deepest: one deeper than the group whose header or tab row is above (into that group). Shallowest:
  the level of the row below (a shallower ghost would take that row from its parent); at the end of a
  top-level tree, top level.
- A dragged group: only levels where it would show after the drop, never inside itself, never into or
  after Default. A dragged tab: only spots among a group's own tabs (above that group's subgroups),
  Default's included; usually one spot, so the column does nothing.
- A row offering no valid spot leaves the ghost where it last stood.
- The top or a blank row above the ghost: a group goes at top level before the row below (the top
  blank row puts it first); a tab has no spot.
