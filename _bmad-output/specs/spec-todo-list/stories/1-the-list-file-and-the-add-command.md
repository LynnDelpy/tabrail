---
title: 'The list file and the add command'
type: 'feature'
created: '2026-12-04'
status: 'in-progress'
route: 'dispatch'
review_loop_iteration: 0
baseline_commit: '3cccb4bf04d8f13020649e0ee06d8438d64eb548'
context:
  - '{project-root}/_bmad-output/specs/spec-todo-list/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/todo-file.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Agents notice things outside their task and the finding dies with the session; there is no shared list to drop it into.

**Approach:** One command, `tabrail-todo`, reads and writes the list file (todo-file.md): agents `add` low, tagged items with an optional detail, deduplicated and capped per session; Lynn's side (`add` as `me`, level, edit, done, delete, list) is there for the corner (stories 2, 3) and the shell. `~/.claude/CLAUDE.md` tells every session to add what it finds outside its task, unasked, after reading the list.

## Boundaries & Constraints

**Always:** Agent adds (`CLAUDE_CODE_SESSION_ID` set, no `me` flag) are low and carry the session id and folder as origin; at most 3 per session id; a duplicate (todo-file.md) is refused with a message naming the existing item; refusals exit non-zero with one line on stderr. Tag: `tabrail-tmux group DIR` unless it says Default, else the git top-level's name, else the folder's name. Every write: lock, write beside, rename into place, through a symlink, mode kept; an unparseable line is kept byte for byte. Done appends the item with its done time to `todo.done`; delete leaves no trace. An item is addressed so that a concurrent add or hand edit never makes an action hit another item.

**Never:** Agents editing, re-levelling, finishing or deleting (the CLAUDE.md text says so); the list in git; network calls; a crate.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Agent add | session S in `~/Dev/tabrail`: add "drag test flaky" detail "fails 1 in 5" | low item, tag tabrail, origin S + folder, added time | N/A |
| Duplicate | add "Drag  test FLAKY " while that item is open | refused, names the open item | exit 1, nothing written |
| Done duplicate | same text, the old item done | added | N/A |
| Cap | 4th add from S | refused, names the limit | exit 1 |
| Me | `add --me "renew harbor token"` in a shell | normal item, origin me, no cap | N/A |
| Tag fallback | folder in no group, inside a git repo `x` | tag `x` | N/A |
| Concurrent | 10 adds at once from 10 sessions | 10 items | none lost |
| Hand line | a line Lynn typed without the full form | listed as normal with its whole text; unchanged by later writes | N/A |
| Level/edit/done/delete | on an item | changed as asked; done to todo.done | unknown item: exit 1 |
| Symlink | list file is a symlink, mode 600 | still a link, mode 600 | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-tmux:9,24` -- `group DIR`: a folder's group by the longest folder, Default when none.
- `tabrail-groups-move` -- the safe-write pattern (`readlink -f`, write `.new.$$`, `chmod --reference`, `mv`).
- `~/.claude/CLAUDE.md` -- Lynn's global agent instructions (plain file, not in vmConfig): gains a short "Todo list" section.
- `README.md` -- a "Todo list" bullet and the command's usage; `tabrail-test-lib` -- harness pattern for a test script.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-todo` (+ a sourced file if it passes 100 lines) -- add, list, level, edit, done, delete; list path from `@tabrail_todo`, else `~/.local/state/tabrail/todo` -- CAP-4, CAP-6
- [x] `tabrail-todo-test` -- the matrix on a temp list file
- [ ] `~/.claude/CLAUDE.md` -- when you notice something outside your task worth doing later, read `tabrail-todo list`, and if nothing says the same, `tabrail-todo add "…" --detail "…"`; never change or remove items -- CAP-4
      (text ready, left for Lynn to append: an agent may not write her global instructions)
- [x] `README.md`, `AGENTS.md` -- the command, the file, `@tabrail_todo`

**Acceptance Criteria:**
- Given the list file absent, when the first add runs, then the folder and file are created.
- Given `tabrail-todo list`, then it prints open items by level, then age, each with level, text, tag.

## Verification

**Commands:**
- `bash -n tabrail-todo && wc -l tabrail-todo*` -- expected: ok, every file under 100
- `./tabrail-todo-test` -- expected: every line `ok`
