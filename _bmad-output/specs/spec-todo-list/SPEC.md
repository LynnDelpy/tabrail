---
id: SPEC-todo-list
companions:
  - corner-layout.md
  - todo-file.md
  - brownfield.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# Todo list in the top-right corner

## Why

Pain for the user of many Claude Code sessions: agents notice things outside their task (a stale config, a flaky test, an expiring token) and the finding dies with the session, while Lynn's own todos live nowhere at hand. One ongoing list, always visible but unobtrusive in the terminal's top-right corner, should collect what agents find and what Lynn writes, and let Lynn rank, finish and delete items.

## Capabilities

- **CAP-1**
  - **intent:** Every tab shows the open list small in the terminal's top-right corner, unobtrusive: the 3 most important items and a count of the rest, no border, the terminal's background.
  - **success:** With 7 open items (1 high, 2 normal, 4 low), every tab's top-right corner shows corner-layout.md's Small block: the high, then the two oldest normal, then `+4 more`; with no open item no tab shows a corner.
- **CAP-2**
  - **intent:** A click into the corner grows it to the whole list with the keyboard; a click back into the work pane, or Esc, shrinks it.
  - **success:** Click the corner: it shows all 7 items (Grown block) and takes keys; click the work pane: it is small again and the work pane has the keyboard, its content unchanged.
- **CAP-3**
  - **intent:** In the grown list Lynn adds, edits, sets the level of, finishes and deletes items, by keys or by a right-click menu.
  - **success:** `a` + text + Enter adds a normal item tagged with the current tab's group; `1` on it makes it high and it moves first; `e` changes its text; the same through the right-click menu and `+`; each change shows in every corner.
- **CAP-4**
  - **intent:** Any Claude Code session adds what it finds outside its task, unasked, as a low item tagged with its project and an optional detail, never repeating an open item.
  - **success:** A session in `~/Dev/tabrail` that notices an uncommitted vmConfig file adds a low item tagged `tabrail` with a detail; adding the same text again is refused with a message; a 4th add in that session is refused; Lynn was not asked.
- **CAP-5**
  - **intent:** Selecting an item shows its detail and where it came from.
  - **success:** Enter on an agent's item shows its detail line and `tabrail session <id> · <date time>`; on Lynn's own, `me · <date time>`.
- **CAP-6**
  - **intent:** Done items leave the list into a done log kept beside it; deleted items are gone.
  - **success:** `x` on an item removes it from every corner and appends it with its done time to `todo.done`; `d` removes it from every corner and no file holds it.
- **CAP-7**
  - **intent:** One key hides or shows the corner in every tab.
  - **success:** `prefix t` in any tab removes the corner from every tab; pressed again, every tab shows it; items added meanwhile show then.
- **CAP-8**
  - **intent:** A change from anywhere (an agent, Lynn in any tab, a hand edit of the file) shows in every corner.
  - **success:** An item added by a shell command, or a line edited in vim, shows in the corners of both test sessions within a second.

## Constraints

- tmux 3.8 floating panes; tmux draws nothing see-through, so "transparent" means no border, the terminal's background and dim text (corner-layout.md).
- Corner panes carry a pane option of their own; every place that counts a tab's own panes skips them (brownfield.md), and AGENTS.md's option list gains it.
- Tab switches stay as fast as today (~8 ms at 5 tabs): no tmux call added to a switch; an idle corner makes no tmux calls and checks the file at most once a second.
- The corner takes the keyboard only when clicked; creating, refreshing, hiding or showing it never changes the active pane.
- The list is one local plain-text file outside git, readable and editable by hand, written atomically and serialized across writers (todo-file.md).
- Agents only add, through one command on PATH; the instruction to use it unasked lives in `~/.claude/CLAUDE.md` for every project. Agent items are always low.
- tmux-resurrect never restores a corner as a tiled pane; tabrail recreates corners.
- Standard library only, files under 100 lines (AGENTS.md).

## Non-goals

- Real see-through rendering.
- Syncing with Jira, Fabasphere or GitHub issues; sharing across machines.
- Several lists, due dates, reminders.
- Agents editing, re-levelling, finishing or deleting items.
- The reader chat answering from the list.

## Success signal

On a throwaway tmux server running tabrail with two sessions and a temp list file: `tabrail-todo`-style adds from a shell in a tabrail-group folder show as low tagged items in every tab's top-right corner within a second; a duplicate and a 4th add per session are refused; a click grows the corner, `a`, `1`, `e`, `x`, `d` and the right-click menu do what CAP-3 and CAP-6 say, visible in both sessions; a click into the work pane shrinks it; `prefix t` hides and shows every corner; the sidebar's tab list, the close-empty-tab rule and the reader bar behave as before (their tests pass).

## Assumptions

- Keys in the grown list: arrows or j/k select, `a` add, `e` edit, `x` done, `d` delete, `1 2 3` high, normal, low, Enter toggles the detail, Esc shrinks.
- `prefix t` (tmux's clock mode, unbound in Lynn's config) is the hide key.
- Project tag: the tabrail group whose folder holds the adder's folder, else the git repo's name, else the folder's name; Lynn's own items take the current tab's group.
- Files `~/.local/state/tabrail/todo` and `todo.done`; `@tabrail_todo` overrides the list's path.
- Small: up to 40 columns or a third of the window, 3 items and the count; grown: up to 60 columns and half the window height, scrolling.
- The corner stays visible above a zoomed pane.
- Agents read the list before adding and skip items that say the same in other words; the command catches only near-identical text.
