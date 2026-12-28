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

Ctrl+Space opens a menu of one-key actions (vmConfig's `tmux-menu.conf`, 20 entries). tabrail's actions and her own tools (lazygit, a `~/Dev` folder picker, the todo list, extrakto) sit in one flat list with no headings, and nothing in it knows about a Claude chat or its push gate. Lynn wants Ctrl+Space to be tabrail's menu, readable by topic, with a chat's push and merge settings and the review on it, and a page that lists every key (2026-12-26: "ein Menü für tabrail allgemein, alles etwas aufgewertet").

## Capabilities

- **CAP-1**
  - **intent:** Ctrl+Space opens tabrail's menu in sections with headings, and her own entries stay hers in a section of their own.
  - **success:** On a throwaway server `tabrail-menu` opened through the outer server's Ctrl+Space shows the headings Chat, Tabs, Panes, Dashboard, tabrail and, where `@tabrail_menu_extra` names a file, Tools (its entries as the file has them); each letter of today's menu (g o f w t Tab d n z s c m x y e r v b k p and C-Space) runs the command it runs today (a test compares the menu's items with the old binding's); no two entries share a letter (the test fails on a duplicate); the menu sits over the current pane, not the sidebar; Ctrl+Space twice still sends it on.
- **CAP-2**
  - **intent:** The menu's Chat section shows this tab's Claude chat and sets it: Push and Merge as the gate resolves them, a letter that cycles each, Review where commits wait.
  - **success:** On a tab whose pane runs a fake Claude, the section reads `Push: blocked` and `Merge: blocked` (after the pane option, the project line or the global value, with where it came from), a letter cycles blocked, once, allowed, default (no value of its own) and the next hook call sees it, `Review (2)` runs the review when `@gate_wait` says 2 (`Review` for a merge's mark); on a tab with no Claude, or with nothing waiting, those entries are greyed.
- **CAP-3**
  - **intent:** One page lists every key tabrail has, and cannot fall behind.
  - **success:** `?` in the menu opens a popup that lists the Alt arrows, the `sidenav` and `panes` tables, the dashboard's keys, the chat's keys and this menu's letters, grouped, read from one file; a test builds a throwaway server from the sourced tmux files and fails when `list-keys` has a tabrail key the file lacks or the file names a key no binding has.
- **CAP-4**
  - **intent:** A tabrail section holds the things about tabrail itself.
  - **success:** Entries for the settings page (`tabrail --settings`), the keys page, restart the sidebars (`tabrail-tmux restart`) and reload the config run what they say; nothing that closes a tab or pane loses the confirm it has today.

## Constraints

- tabrail never edits her `tmux-menu.conf`: the binding that calls `tabrail-menu` is a vmConfig PR she merges after tabrail is pulled, and it moves her own entries into the file `@tabrail_menu_extra` names (the same `display-menu` item syntax, one entry per line). Her real tool names stay in vmConfig, never in this repo.
- The menu is made when it opens (formats and the gate's values as they are then): a run costs at most three tmux calls and no sidebar redraw; no daemon.
- Entry letters are plain (no Shift, no AltGr on the Swiss layout); `tabrail.tmux` is over 100 lines: one `source-file` line more, nothing else; files under 100 lines; README, AGENTS.md (the option, the file, the keys table) and CHANGELOG with `Check:` bullets; synthetic names; throwaway servers, one test at a time, her groups hash around each.
- The Chat section reads `@gate_*` and the settings through `tabrail-gate` (spec-chat-gate); where the gate is off in the settings page the section is greyed and says so.

## Non-goals

- Nested submenus, mouse use of this menu, theme or look changes (the look is the next spec), changing the sidebar's right-click menus, her tools' content.
- Showing the menu from the sidebar by a click.

## Success signal

On f4l002 after the vmConfig PR, Ctrl+Space shows tabrail's menu by topic with her tools under Tools, `p`-style letters work as before, a Claude tab's push and merge can be flipped from it, and `?` lists every key.

## Assumptions

- Section order follows today's menu: Chat, Tabs, Panes, Dashboard, tabrail, Tools.
- Review and the Chat rows come with the gate stories 2, 4, 5 and 6; the rest does not need them.
- A greyed entry is one whose name starts with `-` in `display-menu`.

## Open Questions

1. Section order and names: from today's menu, Lynn may change them.
2. A click on an empty sidebar row opening this menu: not specced.
