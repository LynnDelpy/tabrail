---
id: SPEC-tabrail-menu
companions:
  - ../spec-chat-gate/push-gate.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete contract for what to build, test and validate. Derived from `.memlog.md`.

# tabrail menu: Ctrl+Space, one menu for everything tabrail

## Why

Ctrl+Space opens a menu of one-key actions. tabrail's actions and the user's own tools sat in one flat list in vmConfig, and nothing in it knew about a Claude chat or its push gate. Lynn wants Ctrl+Space to be tabrail's menu with a chat's push and merge settings and the review on it, and a page that lists every key (2026-12-26: "ein Menü für tabrail allgemein, alles etwas aufgewertet"). The first version had headings and greyed entries; on their terminal, which shows no dim, it read as one long list of live entries (2026-12-31: "now that looks pretty bad?"), after they had already asked for things to be "like it was before", naturally integrated (2026-12-29).

## Capabilities

- **CAP-1**
  - **intent:** Ctrl+Space opens tabrail's menu, read like the one it replaced: groups with a line between, the user's own entries first.
  - **success:** Through the outer server's Ctrl+Space: the entries of the `@tabrail_menu_extra` file as it has them, then `w Tab d s` (`n z` in the dashboard only), `c m x v b k p`, the chat's, `y i ? r` and `send Ctrl+Space`, with one separator between groups and none leading, trailing or double; no headings, no greyed entry, nothing that needs dim; every letter of the old menu runs what it ran where it did something; no two of tabrail's own entries share a letter, and a letter of the user's file that repeats one wins; the menu sits over the current pane; Ctrl+Space twice still sends it on.
- **CAP-2**
  - **intent:** On a Claude tab the menu shows that chat and sets it: push and merge as the gate resolves them, a letter that cycles each, review where commits wait.
  - **success:** On a tab whose pane runs a fake Claude the menu reads `push: blocked` and `merge: blocked` (after the pane option, the project line or the global value, with where it came from), a letter cycles blocked, once, allowed, default and the next hook call sees it, `review (2)` runs the review when `@gate_wait` says 2 (`review` for a merge's mark), and the done switch is there; an entry that cannot work (no Claude, the chat menu off, the gate off, nothing waiting) is not there at all.
- **CAP-3**
  - **intent:** One page lists every key tabrail has, and cannot fall behind.
  - **success:** `?` in the menu opens a popup that lists the Alt arrows, the `sidenav` and `panes` tables, the dashboard's keys, the chat's keys and this menu's letters, grouped, read from one file; a test builds a throwaway server from the sourced tmux files and fails when `list-keys` has a tabrail key the file lacks or the file names a key no binding has.
- **CAP-4**
  - **intent:** The menu reaches the things about tabrail itself.
  - **success:** Entries for the settings page (`tabrail --settings`), the keys page and reload the config (which restarts the sidebars) run what they say; nothing that closes a tab or pane loses the confirm it has today.

## Constraints

- tabrail never edits her `tmux-menu.conf`: the binding that calls `tabrail-menu` is a vmConfig PR she merges after tabrail is pulled, and it moves her own entries into the file `@tabrail_menu_extra` names (the same `display-menu` item syntax, one entry per line). Her real tool names stay in vmConfig, never in this repo.
- The menu is made when it opens (formats and the gate's values as they are then): a run costs at most three tmux calls and no sidebar redraw; no daemon.
- Entry letters are plain (no Shift, no AltGr on the Swiss layout); `tabrail.tmux` is over 100 lines: one `source-file` line more, nothing else; files under 100 lines; README, AGENTS.md (the option, the file, the keys table) and CHANGELOG with `Check:` bullets; synthetic names; throwaway servers, one test at a time, her groups hash around each.
- The chat's entries read `@gate_*` and the settings through `tabrail-gate` (spec-chat-gate); what cannot work is left out, never greyed.

## Non-goals

- Headings, greyed entries, nested submenus, mouse use of this menu, theme or look changes (the look is the next spec), changing the sidebar's right-click menus, her tools' content.
- Showing the menu from the sidebar by a click.

## Success signal

On f4l002 Ctrl+Space looks like the menu Lynn had, with a chat's push and merge on a Claude tab, and `?` lists every key.

## Assumptions

- Group order: the user's tools first as in the old menu, then tabs, panes, the chat, the rest.
- A short window loses the separators first, then the done switch.

## Open Questions

1. Group order and names: Lynn may change them.
2. A click on an empty sidebar row opening this menu: not specced.
