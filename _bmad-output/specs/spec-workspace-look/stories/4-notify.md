---
title: 'Notifications'
type: 'feature'
created: '2026-12-26'
status: 'in-review'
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
- Built: `src/hub/chats.rs` (the subscription's format, `change`), `notify.rs` (`plan`), `desktop.rs`; `out.rs` (`Up::Chat`), `side.rs`, `hub.rs`; `settings/rows.rs`, `env.rs`, `page.rs`; `test/tabrail-notify-test`, `-more`, `tabrail-perf-test-cpu`.

## Design Notes (rulings of the spec chat, 2026-12-28; the frozen block above is untouched)

- Detection: one tmux subscription, `refresh-client -B 'tabrail-chat:@*:FORMAT'`, sent by the hub at its start (`State::own`). The hub reads nothing of a chat otherwise (only `%output`, and its own commands' replies go to nobody), so what it learns arrives in the value: `WINDOW|VIEW|CLAUDE|WAIT|QUIET|FINISHED|NAME`, the name last (`splitn`). Hook state only: the session record's corrections are invisible (README Not seen). `out.rs` takes the lines as `Up::Chat` like `%pause`, never as a sidebar's notification.
- Classes: needs you is `@claude` waiting or `@gate_wait` set (as `model/wait.rs` parses it, a regex in the format), a note when it goes false to true; done is `@claude` done from another state with nothing that needs you and no pane with `@notify_done off`. `failed` is not notified. None for the window in view, for a first sighting, or with `Notify` off.
- In view: `window_active` and a client that is no control client attached to the window's session (`session_attached` counts the hub's own client). Message and bell go to every non-control client of the server (the bell is a BEL into the chat window's pane: tmux's own bell settings decide, and `alert-bell` reaches that session's clients only), the desktop needs no client.
- `@notify_done`: read only (any pane of the window with the value `off`); `Tell me when it is done` was never built in the chat menu: look story 5 adds entry 4 to both menus. `@finished`: written by the hub for a window with a chat (`@claude` not empty) where done is new and the window is not in view, whatever `Notify` says, and cleared for such a window in view; a tab with no chat keeps the shell hook's. Two hubs (rebuild with old sidebars, grouped sessions) notify twice: accepted, README.
- The row `Notify`: `Kind::Choice` off, message, bell, desktop, last in the page (no row reordered), `needs notify-send` for the value `desktop` only (the row stays switchable, the hub runs nothing and falls back to nothing), read by the hub at each change. The popup stays `-h 30`: 28 lines and a border of 2, no slack (the page test).
- `notify-send`: one process by argv, no shell and no wrapper, a thread kills it at 8 s (`TABRAIL_NOTIFY_WAIT`, 1 to 8). Text `tabrail` and `NAME: needs you` / `NAME: done`, NAME the window's name cut at 30, control characters taken out, `<>&` blanked for the desktop; for the message the name is expanded by tmux (`#{l:#{=30:window_name}}`) and is never part of a command's text.

## Tasks & Acceptance

**Execution:**
- [x] The detection of a change, the delivery, the settings row, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the fake tool's log and the tmux message.
- Given every file, then none is over 100 lines.

## Implementation Notes

- **`session_id` in a `#{L:}` loop is the window's** (tmux hands the loop the outer session): my first "in view" compared it with the hub's own id and was true for any client of any session; found by the second-session test. The format compares `client_session` with `session_name` and needs no session id, so `subscribe()` and `plan()` take none.
- **`next-window` and `last-window` run `after-select-window`** in tmux 3.8 (probed: there is no `after-next-window`), so the hub's clear of `@finished` is not what clears it there; it covers what runs no such hook (`new-window` is the test's case). README and AGENTS.md say so; the readings had it the other way round.
- **`idle=` of the perf line is already the tmux server's CPU** (`cpu()` reads the server's `/proc` stat), so `srv=` would repeat it: the sibling `tabrail-perf-test-cpu` adds `hub=` only.
- The delivery for `desktop` is chosen in `notify::plan` and started in `side.rs`; `desktop::start(program, body)` is split from `send` so a machine without the tool is a unit test. The message and the bell are tmux commands of `State::own` (one `if` answered twice: the marker handles it).
- `rows::lacks` (new) says `needs notify-send` for a Choice row's value, `rows::missing` stays the Features' (a key on a Feature that lacks something does nothing, on `Notify` it still cycles).
- What a done chat with `@finished` set draws (the existing Done path), now that the hub writes it: the sidebar's row text is the status's `✓ took` in the done colour with or without it (`status.rs` reads `@finished` only for a window with no Claude state and for an idle Claude in a split tab: `own()`), the agents panel and the block read it through `look/class.rs` `unseen` and give the chat the Done mark and its place (after working, before idle). No pin moves: cargo is 741 + 7 as it was plus this story's tests, and the shell tests that put a chat in `done` (agents-block 22, dash-agents 37, jump 17, split 15, jump-pane 20) pass unchanged.
- Cleaned a leftover of story 3: `src/settings/tests.rs` imported `rows::{value, ROWS}` it no longer uses (a test-build warning).

## Verification

**Commands:**
- `cargo test`, `test/tabrail-notify-test`, `test/tabrail-shown-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
