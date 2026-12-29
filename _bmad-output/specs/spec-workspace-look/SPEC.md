---
id: SPEC-workspace-look
companions:
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete contract for what to build, test and validate. Derived from `.memlog.md`.

# Workspace look: marks, themes, notifications

## Why

Lynn works all day in tabrail and wants it to look and behave more like herdr (GitHub issue #128, part 5): one mark per state that reads without colour, themes by name, and a message when a chat needs her or is done. Her correction (2026-12-29): the chats stay in the groups and on their tabs, as before; the list of chats is the dashboard's agents panel, and the sidebar draws no second one.

## Capabilities

- **CAP-1**
  - **intent:** Every Claude chat has one mark for its class: needs you, working, done and not yet looked at, idle, failed; a coloured dot by default, a glyph of its own per class by a setting.
  - **success:** A pure function maps a tab's state (the hook's `@claude`, the record's corrections, the gate's mark `@gate_wait`) to one of the five classes with tests for every state `status.rs` knows; the marks differ in glyph for all five classes under `shapes` and in colour under `dots`; the agents panel draws them.
- **CAP-2** (retired 2026-12-29, id never reused: the agents block at the top of the sidebar, built in story 2, removed by story 6)
- **CAP-6**
  - **intent:** A chat that needs Lynn cannot hide in the groups: in a folded group or out of the scroll window it still shows.
  - **success:** With a chat that needs her (waiting, or a refused push or merge) in a tab that is not the shown one, a folded group's header and the `▲ N more` or `▼ N more` marker that stands for its row carry the needs-you mark of story 1 (its colour, the glyph of `Status marks`); no other state shows there; with no such chat, or the tab in view, every line is byte for byte what story 6 leaves; the sidebar adds no tmux call, no setting and no row.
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
- The sidebar has one list, the groups. No second list of chats, no pinned block, no heading over the groups: the lines are those of release 2026-12-24 until story 7's mark. No extra tmux call per redraw: everything comes from the frame's one ask.
- With every new feature off the sidebar's lines are byte for byte as before; idle cost unchanged (`tabrail-perf-test` at 75 tabs, ABBA, no regression).
- A notification is made where the hub sees the change (one per session), never per sidebar; delivery `off` by default; `notify-send` is looked for on PATH and the settings row says `needs notify-send`.
- Settings live in story 1 of spec-chat-gate's file and page; names listed in AGENTS.md. Public repo: synthetic names; files under 100 lines; README, AGENTS.md and CHANGELOG with `Check:` bullets; throwaway servers, one test at a time, her groups hash around each.

## Non-goals

- Changing Claude's states or how the hook writes them; per-pane entries for a split tab (one entry per tab, its winner); dragging an entry; a sound; herdr's workspaces, spaces and command palette; a second status bar; the browser and Obsidian (later specs).

## Success signal

On f4l002 the sidebar looks as it did on 2026-12-24, a chat that needs her cannot hide in a fold, the colours are the theme she picked, and a chat that finished while she was elsewhere said so once.

## Assumptions

- Story 7's mark is the class mark of story 1 for needs you only: waiting, or a refused push or merge, never for the tab in view (as the notifications).
- `done` means the state is done and the tab has not been shown since (the finished mark `@finished`: only the shell-command hook sets it today and nothing sets it when a chat stops, so story 1 reads it as it is and a finished chat reads Idle until story 4's hub writes it where it sees a chat go to done on a tab that is not shown).
- The default theme is today's palette, so nothing changes until she picks one.

## Open Questions

1. Whether the mark on a folded header and the scroll markers is wanted at all (story 7 can be dropped on her word).
2. The glyphs and theme names are proposals: she can change them in the page.
