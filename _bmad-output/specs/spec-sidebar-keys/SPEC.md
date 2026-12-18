---
id: SPEC-sidebar-keys
companions:
  - ../spec-dashboard/SPEC.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Sidebar keys: walk the tab list from the keyboard

## Why

Lynn has about 75 tabs in some 35 groups. The sidebar shows them, but moving through them takes the mouse or Alt+1..9 (window numbers, not the sidebar's order). She wants to move up and down inside the group she is in, from group to group and fold a group, from the keyboard alone, and said so for the whole tool: "the sidebar with only the keyboard".

## Capabilities

- **CAP-1**
  - **intent:** One key goes to the previous or next tab of the current tab's group, in the order the sidebar draws them.
  - **success:** On a throwaway server with three groups of four tabs, Alt+Down from the second tab of a group shows the third, Alt+Up the first; at the last tab Alt+Down stays and a message says so; the tabs are those the sidebar draws, in its order (a test reads the sidebar rows with `capture-pane` and compares); no mouse event.
- **CAP-2**
  - **intent:** One key goes to the previous or next group, and one key folds or unfolds the current tab's group.
  - **success:** Alt+Right from a tab of group 1 shows the first tab of the next group that is drawn and not folded (groups in the groups file's order, Default last, a subgroup after its parent's tabs, an empty or unknown group never); Alt+Left goes back; from the dashboard (no group) Alt+Right goes to the first group; the fold key toggles `@sidebar_fold` as a click on the group's header does and the sidebar shows it within a second.
- **CAP-3**
  - **intent:** The same moves work from a key table that only needs keys known to reach tmux, entered from the Ctrl+Space menu.
  - **success:** Ctrl+Space `s` enters the table `sidenav`; `↑` `↓` (`k` `j`) move inside the group, `←` `→` (`h` `l`) between groups, Space folds, Enter, Esc or `q` leave; each move stays in the table; any other key leaves it and is dropped; the table needs no Alt key.

## Constraints

- Keys are root-table bindings (Lynn's prefix is `None`, README and AGENTS.md); the direct keys are Alt+Up, Alt+Down, Alt+Left and Alt+Right. No Shift: Claude Code uses Shift+arrows to select text. No bare key, no per-keypress cost: a format runs only when its key is pressed; the keys sit in a new sourced `tabrail-keys.tmux` (`tabrail.tmux` is over 100 lines), and a user may rebind them there. Free today: zsh binds only Ctrl+Left/Right of the modified arrows, KDE's global arrows use Meta, tmux's root table holds only M-1..M-9 and C-Space of hers, Claude Code binds Alt+Up/Down only in `claude agents` and a diff panel. Konsole's keytab passes Alt+arrows as `ESC [ 1 ; 3 A..D` and tmux has `extended-keys on`: not yet seen on her terminal, so CAP-3 is the way that cannot fail.
- The order is what the sidebar draws, computed outside the Rust binary by one `tmux list-windows` call, `tabrail-groups tree` and `@sidebar_fold` (one call to look, at most one to move, as `tabrail-jump`); a test compares it with the sidebar's rows so the two cannot drift. Tabs whose `@group` is not in the file are never drawn and are skipped; the dashboard's pinned row (spec-dashboard CAP-11) is in no group; reader, slot, corner and sidebar panes are not tabs.
- Moving switches the tab at once; there is no cursor apart from the current tab. No wrap. Alt+0, Alt+1..9 and the mouse are unchanged; no hook, nothing on a tab switch.
- Files under 100 lines, new bindings and the table name `sidenav` in AGENTS.md, README documents the keys.

## Non-goals

- Browsing the sidebar with a cursor before switching, a sidebar that holds the keyboard, moving or reordering tabs or groups by key, keys for the dashboard's panels (spec-dashboard), Shift variants, changing the sidebar's rows.

## Success signal

On a throwaway server with groups, subgroups, a folded group, an unknown-group tab and a dashboard, the direct keys and the `sidenav` table walk exactly the tabs and groups the sidebar draws, with no mouse event; Lynn's Alt+Up and Alt+Down in a Claude tab do or do not reach tmux, and the table works either way.

## Assumptions

- Group navigation lands on the group's first tab and skips folded groups (what is hidden is not visited); tab navigation inside the current group works in a folded group. Messages at an end are a one-second `display-message`. The fold key is modal only (Space), since no direct key is free for sure.

## Open Questions

1. Moving a tab or group by key (a keyboard drag), and landing on a group's last visited tab, are not specced.
2. Alt+Left/Right may be Claude Code's word jump in the chat input (the docs name no default); if it is, the modal table is the way and the direct pair moves.
