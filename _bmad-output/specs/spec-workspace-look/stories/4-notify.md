---
title: 'Notifications'
type: 'feature'
created: '2026-12-26'
status: 'ready-for-dev'
baseline_commit: '67edfa7'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-workspace-look/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** a chat that needs Lynn or finishes while she is in another tab says nothing until she looks (SPEC CAP-4).

**Approach:** where the hub sees a chat's change (`src/hub/watch.rs` and its state; one hub per session), a change to needs you (waiting, a blocked push) or to done on a tab that is not the one shown makes one notification by the delivery in the settings (`Notify`: off (default), message, bell, desktop): a `display-message` on the client, the terminal bell, or `notify-send` with the chat's tab name and state (a row says `needs notify-send` where it is missing). A chat's `Tell me when it is done` (spec-chat-gate's menu, an option on its pane) off means no done notification for it; needs you notifies regardless. The same change is never notified twice, however many sidebars run.

## Boundaries & Constraints

**Always:**
- One notification per change per chat; none for the tab in view, none while delivery is off, none at a hub's start for states already there.
- The hub makes it, never a sidebar; at most one `notify-send` process per notification, not waited on beyond a timeout.
- Files under 100 lines; unit tests beside; `test/tabrail-notify-test` with three sidebars, a fake `notify-send` on PATH in a folder of its own and a fake chat's `@claude`; README, AGENTS.md (options, the rule), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** a sound; a notification text with her command lines or paths; blocking the hub on the desktop.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Needs you | a hidden tab's chat goes to waiting | one notification | N/A |
| Done | a hidden tab's chat goes to done | one, unless its done switch is off | N/A |
| In view | the shown tab's chat | none | N/A |
| Many sidebars | three sidebars see it | one | N/A |
| Off | delivery off | none | N/A |
| Hub start | chats already waiting | none | N/A |
| No tool | `notify-send` missing | the row says so, nothing runs | N/A |
| Blocked push | `@gate_wait` set | needs you | N/A |

</frozen-after-approval>

## Code Map

- `src/hub.rs`, `src/hub/watch.rs`, `src/hub/state.rs`, `src/status.rs` (what counts as waiting and done), story 1 and 4 of spec-chat-gate, `tabrail-corner` (a fake tool in a test's own folder).
- Tests: `src/hub/watch/tests.rs`, `test/tabrail-notify-test`.

## Tasks & Acceptance

**Execution:**
- [ ] The detection of a change, the delivery, the settings row, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the fake tool's log and the tmux message.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-notify-test`, `test/tabrail-shown-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
