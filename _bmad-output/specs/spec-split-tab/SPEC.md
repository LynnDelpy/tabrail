---
id: SPEC-split-tab
companions:
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Split tab: several panes in a tab's work area

## Why

GitHub issue #94. A tab holds one work pane next to the sidebar, so watching a second agent, or an agent and a shell, means switching tabs. Lynn wants to split a tab's work area, side by side or stacked, with the sidebar staying where it is. tmux already splits; what is missing is tabrail's side of it: how the row shows a split tab, whose Claude state it shows, the keys, and that a save, a restore and a restart leave it whole.

## Capabilities

- **CAP-1**
  - **intent:** A tab with several work panes is one row, and its Claude state is the pane's that needs her most.
  - **success:** On a throwaway server a window with a shell pane and two Claude stubs is one row with a count mark `2`-or-more; its state is `waiting` while one Claude waits and the other works, then `done` or `idle` once both are; a Claude in the inactive pane makes the row show Claude's state; the row of a window with one work pane is byte for byte what it is today; closing the last work pane closes the tab as today.
- **CAP-2**
  - **intent:** From the keyboard (the Ctrl+Space menu) a tab's work area is split, a pane is closed and the keyboard moves between panes, with the sidebar and the reader strip untouched.
  - **success:** The menu entries split side by side and stacked create a pane in the current pane's folder inside the work area; a key table `panes` moves between panes (arrows, `h` `j` `k` `l`), splits, closes and leaves; after each of them the sidebar's width, its height, the reader strip's size and place, `@sidebar_width` and every other tab are exactly as before (`window_layout` of the sidebar and strip panes, the test's check); in a dashboard tab they refuse with a message.
- **CAP-3**
  - **intent:** A split tab survives a save, a restore and `tabrail-tmux restart`.
  - **success:** A throwaway server with a split tab (two shells and a Claude stub) saved by resurrect, killed and restored has the same layout, the same programs and the sidebar and reader strip where they were; `tabrail-tmux restart` leaves every work pane and its process alive; the restored Claude panes each resume their own conversation (spec-restore story 3 is a precondition).

## Constraints

- One row per tab (the window is the unit of groups, drag, jump, nav and timers); the count mark is at most two cells before the program text and only for two or more content panes; name, program and fields follow the active pane as today (`src/model.rs` `tabs()`); the model also says "Claude runs here" when any content pane runs claude (`status.rs` reads only the active pane's command today).
- The Claude state: the hook (`~/Dev/vmConfig/tmux-claude-state`) writes each Claude's own pane options and the window options become the winner's; the winner: waiting, failed, done, working (thinking, writing, running, reading, searching, delegating), idle; ties by the oldest `@claude_since`. One tmux client per event stays, no extra read for a window with a single content pane (a format decides in tmux); the existing tests stay green unchanged for a single Claude; `SessionEnd` clears the pane's options and recomputes the window's.
- Splitting acts on the active content pane only (`split-window -t PANE -c "#{pane_path}"`), never the sidebar, the reader pane or a slot, a corner or a dashboard panel; never `resize-pane -x/-y 999` or a layout command that reaches the sidebar's split (AGENTS.md: `resize-pane -x` on a pane as wide as its split climbs to the sidebar's); `@sidebar_width` is never written; the reader strip goes back across the bottom as it does after any layout change. Menu keys are not reused (read `tmux-menu.conf`); the table `panes` follows `sidenav`'s rules (`tabrail-keys.tmux`: arrows and `h j k l` move and stay, Esc, `q` and Enter leave, any other key leaves and is dropped).
- Files under 100 lines; README, AGENTS.md (the mark, the table `panes`, the hook's pane options), CHANGELOG lines with `Check:` bullets; synthetic names; a test never touches her live tmux; vmConfig changes through `lde/` branch, PR and merge with her `tabrail-groups.conf` untouched.

## Non-goals

- A row per pane, a pane picker in the sidebar, moving a pane to another tab, saved layouts or templates, resizing by key (tmux's mouse drag stays), zoom, per-pane Claude states in the sidebar (the winner is shown), the dashboard's panels (not splittable), more than the tmux layouts a split gives.

## Success signal

On a throwaway server a tab is split twice from the menu and the table, two Claude stubs and a shell work in it, the row shows the count and the most urgent state, the sidebar and strip never move, and a save, kill and restore brings it back whole. In Lynn's hands: two agents visible at once in one tab, and the sidebar still tells which one waits.

## Assumptions

- A split window's content panes are all the panes that are not `@sidebar`, `@reader`, `@reader_slot` or `@corner` (as the model's list says). resurrect restores a window's layout and panes by itself.

## Open Questions

1. Defaults taken, for her veto: one row per tab with a count mark; the state of the most urgent Claude; menu entries and a modal table, no new root key (Alt letters are taken); the dashboard is never split.
2. If tmux's `#{P:}` loop cannot decide the winner without a read in the hook, the story may use one read only when a window has two or more content panes, and says so in its notes.
