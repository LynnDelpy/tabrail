---
title: 'The per-chat done switch in the chat menus'
type: 'feature'
created: '2026-12-28'
status: 'ready-for-dev'
baseline_commit: 'b0e17cb'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-workspace-look/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** story 4 reads a chat's pane option `@notify_done`, and nothing sets it: issue #128's per-chat menu item `Tell me when it is done: on/off` was never built (SPEC CAP-5).

**Approach:** one entry in each chat menu, the sidebar's right-click menu of a Claude tab (`src/menu/chat.rs`) and the Chat section of Ctrl+Space's menu (`tabrail-menu-chat`): `Tell me when it is done: on` or `off`, the chat's current value, one press switches it. Turning it `off` sets the chat's pane option `@notify_done` to `off`, turning it `on` unsets the option (an absent option is `on`). The value comes from the one `list-panes` each menu already reads: no new tmux call per redraw, no new process. The entry follows the chat's other entries (none for a tab with no Claude; the chat menu `off` in the settings takes it away as it takes theirs) and does not depend on the gate row. The menus' cut rules for short terminals count it and their pins hold at every height.

## Boundaries & Constraints

**Always:**
- The option's name and meaning are story 4's: `@notify_done`, any pane of the window with `off` silences that window's done notification, needs you ignores it. The entry writes that option and nothing else; the gate's entries keep their keys and values.
- The press runs a tmux `set-option -p` (or `-pu`) on the chat's pane id, checked as `%N`; commands hold ids and the install dir only (the hostile-name test of `tabrail-menu-test` covers the new line); the chat is the one `Tab::chat` names, as for Push and Merge.
- Files under 100 lines; unit tests beside; the menus' shell tests extended (the entry, its press both ways on a throwaway server, and story 4's done notification then absent and present); README, AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a second place for the switch (a settings row, another option); a change to the numbers or the values of the gate's entries; a menu taller than its client.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Default | chat with no `@notify_done` | entry reads `on`; a press sets it `off` | N/A |
| Off | `@notify_done off` | entry reads `off`; a press unsets it | N/A |
| Other value | `@notify_done` is anything but `off` | reads `on` | N/A |
| No chat | tab with no Claude | no entry (or greyed with the others) | N/A |
| Menu off | settings `menu off` | none, as for the gate entries | N/A |
| Short terminal | too few rows for the entry | left out, the other entries as before | N/A |
| Split tab | several panes | the chat's pane, as for Push | N/A |

</frozen-after-approval>

## Code Map

- `src/menu/chat.rs` (`entries`, `TALL`, `extend`), `src/menu.rs`, `src/model.rs` (the field), `tabrail-menu-chat` (`CHAT_FMT`, `chat_section`), `tabrail-menu` (its cut rules and comment), story 4's reader of the option.
- Tests: `src/menu/tests`, `test/tabrail-menu-test` and the sidebar menu's shell test, `test/tabrail-notify-test`.

## Tasks & Acceptance

**Execution:**
- [ ] The entry in both menus, the cut rules and pins, the tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the menu's text and the pane's option.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-menu-test`, the sidebar menu's shell tests, `test/tabrail-notify-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
