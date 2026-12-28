---
id: SPEC-workspace-look
companions:
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete contract for what to build, test and validate. Derived from `.memlog.md`.

# Workspace look: marks, an agents block, themes, notifications

## Why

Lynn works all day in tabrail and wants it to look and behave more like herdr (GitHub issue #128, part 5): the chats that need her at the top, one mark per state that reads without colour, themes by name, and a message when a chat needs her or is done. Today the sidebar is one list of groups; which chat waits shows only on its own row, somewhere in 75 tabs.

## Capabilities

- **CAP-1**
  - **intent:** Every Claude chat has one mark for its class: needs you, working, done and not yet looked at, idle, failed; a coloured dot by default, a glyph of its own per class by a setting.
  - **success:** A pure function maps a tab's state (the hook's `@claude`, the record's corrections, the gate's mark `@gate_wait`) to one of the five classes with tests for every state `status.rs` knows; the marks differ in glyph for all five classes under `shapes` and in colour under `dots`; the agents panel draws them.
- **CAP-2**
  - **intent:** The chats are at the top of the sidebar, the ones that need Lynn first, and a click takes her there.
  - **success:** With 12 fake Claude tabs in 6 groups on a throwaway server, the sidebar shows a pinned heading `AGENTS`, one line per chat ordered needs you, failed, working, done, idle (name, mark, state text, note line where one exists), then `PROJECTS` and the groups as today; the block is at most a third of the pane and ends with `+N more`; a left click on a chat's line switches to its tab and gives the keyboard to that Claude (`tabrail-jump`'s rule), a right click opens the tab's menu; with the setting off, or a pane under 20 rows, the sidebar is byte for byte what it draws today (the pinned tests); clicks, menus, drags, the scroll view and `tabrail-nav` agree with the lines drawn.
- **CAP-3**
  - **intent:** The colours are a theme chosen by name, light or dark, from one source.
  - **success:** The settings page offers at least `catppuccin-mocha` (the default, today's colours byte for byte), `catppuccin-latte`, `tokyo-night`, `gruvbox` and `terminal` (the host terminal's own colours); a theme names every key of the palette; `TABRAIL_PALETTE` still wins over it; a light and a dark name with auto-switch follows a setting; a single colour can be overridden in the settings file; the sidebar, the panels and the corner draw from the same set (a test lists the keys each reads).
- **CAP-4**
  - **intent:** A message tells Lynn when a chat needs her or is done, once, never for the tab she is looking at.
  - **success:** With delivery set to the tmux message, the bell or `notify-send` (a fake on PATH), a fake chat's change to waiting or done produces exactly one notification however many sidebars run (three sessions' worth of sidebars in the test), none for the tab shown, none while delivery is off; a chat with `Tell me when it is done` off gets no done notification, needs you notifies regardless.
- **CAP-5**
  - **intent:** Lynn switches the done notification off for one chat in the chat menu, as issue #128 lists it.
  - **success:** The sidebar's chat menu and Ctrl+Space's Chat section each have `Tell me when it is done: on|off` for the tab's chat; a press sets the pane option `@notify_done` to `off` or unsets it, the label shows the current value from the menu's one list-panes, the menus' cut rules and pins hold at every height, and with the option off story 4's done notification stays away while needs you still comes.

## Constraints

- The state machine is untouched: `tmux-claude-state`, `status.rs`, `record.rs` and spec-claude-stale-state's rules stay as they are; the look reads their result. The five classes are a function over it, in one file.
- The agents block is lines, not a second list: each line has a `Row` the clicks and menus resolve (rows are per screen line, `menu.rs write`), the lines are pinned like the dashboard's row (`draw/pin.rs`), and the scroll view counts them in its pinned height. No extra tmux call per redraw: everything it draws comes from the frame's one ask.
- With every new feature off the sidebar's lines are byte for byte as before; idle cost unchanged (`tabrail-perf-test` at 75 tabs, ABBA, no regression, also with the block on).
- A notification is made where the hub sees the change (one per session), never per sidebar; delivery `off` by default; `notify-send` is looked for on PATH and the settings row says `needs notify-send`.
- Settings live in story 1 of spec-chat-gate's file and page; names listed in AGENTS.md. Public repo: synthetic names; files under 100 lines; README, AGENTS.md and CHANGELOG with `Check:` bullets; throwaway servers, one test at a time, her groups hash around each.

## Non-goals

- Changing Claude's states or how the hook writes them; per-pane entries for a split tab (one entry per tab, its winner); dragging an entry; a sound; herdr's workspaces, spaces and command palette; a second status bar; the browser and Obsidian (later specs).

## Success signal

On f4l002 the sidebar's top shows which chats need her, a click goes there, the colours are the theme she picked, and a chat that finished while she was elsewhere said so once.

## Assumptions

- All chats are listed, idle last, cut by the third-of-the-pane rule; one entry per tab.
- `done` means the state is done and the tab has not been shown since (the finished mark `@finished`: only the shell-command hook sets it today and nothing sets it when a chat stops, so story 1 reads it as it is and a finished chat reads Idle until story 4's hub writes it where it sees a chat go to done on a tab that is not shown).
- The default theme is today's palette, so nothing changes until she picks one.

## Open Questions

1. Idle chats in the block or only those with something to say.
2. The glyphs and theme names are proposals: she can change them in the page.
