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
- **The format's cost** (`src/hub/chats/format.rs`, its header has the figures): tmux expands it for every window of the session once a second, so a plain window must cost a lookup and a constant. The first probe (75 plain windows, 0.12%) had no sidebar, reader bar or corner per window, and the harness's 4 panes a window made every `#{P:}` loop four formats. The harness's Claude tabs (`CLAUDES=N`) have a mark and no `@claude`, so its block run exercises the plain path; the chat path's cost (10 chats +0.03% over plain, 30 +0.10%) is the bench's. The format file is split out of `chats.rs` (over 100 lines otherwise).
- Cleaned a leftover of story 3: `src/settings/tests.rs` imported `rows::{value, ROWS}` it no longer uses (a test-build warning).

## Review Triage Log

Three reviewers (blind 13 findings, edge-case 8 and 2 claims, verification-gap 4 gaps and 5 others) and the advisor's two passes; duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Blind, edge-case: a stale `@gate_wait` (a push that later went through leaves it) mutes every later note of that chat | medium | wontfix, documented | the sidebar's class is needs you while the mark is set, so the hub agrees with what is drawn, and "a blocked push while it waits adds none" is the reading the spec chat accepted; README Not seen says that chat gets no note until the mark goes |
| Blind, edge-case, verification-gap: text that says nothing sets `@finished` (README 340 and 360, CHANGELOG's three `Known` clauses, `look/class.rs` `unseen`) | medium | patch | reworded: the hub writes it for a chat that finished out of view, one that finished on the tab in view reads idle |
| Blind, edge-case: AGENTS.md says the perf line has `srv=`; README's perf row says nothing of `hub=`; the 1 ms a second at 75 windows is recorded nowhere | medium | patch | AGENTS.md and README say `idle=` is the server's and `hub=` the hub's; the figure is in the Verification record |
| Blind: the perf harness never flips a chat or turns Notify on, so the plan and spawn path is unmeasured | low | wontfix | the spec chat's ABBA decides (a state flip costs a parse and a compare in the hub's thread); said in the PR |
| Blind, verification-gap: `tabrail-perf-test-cpu` has no guard (a syntax error shows 12 minutes in), `hubpct` can print a negative or a healthy 0.00 | low | patch | `bash -n` of it in `tabrail-perf-test-mem-test`; `hubticks` says `none` with no hub, `hubpct` says `n/a` for none or a decrease |
| Blind: no signal where `notify-send` fails or is missing (no fallback to `message`) | low | wontfix | the spec chat's ruling F7 (no fallback, the row says it); README Not seen names the bus and display |
| Blind: the 30-character cut differs between delivery paths (columns by tmux, characters by `clean`) | low | patch | README says columns for the message and characters for the desktop |
| Blind, edge-case: only `@gate_wait` is kept free of control characters in the raw subscription value; a newline in `@claude` would put a `%exit` on a line of its own and end the hub's reader | high | patch | probed on 3.8 (tmux writes the value raw, window names cannot hold a newline): the format lets `@claude` through as lowercase letters (else `?`) and `@finished` as `1`; pinned by `subscribe`'s test; shell-only mutants for each |
| Blind, edge-case, verification-gap: the `@gate_wait` rule exists twice (the format's regex, `model/wait.rs`) with nothing between them | medium | patch | `tabrail-notify-test-more` runs `0;/r/x`, `2`, `merge;`, `007;/r` (none) and `merge;/r/x` (one call) through live tmux; README names the two known differences (a count beyond 64 bits, a mark on a pane that is not the chat's) |
| Blind, verification-gap: `failed`, `idle`, `thinking` never yield a note is unpinned; a failed turn is arguably needs you | medium | patch (pin), wontfix (class) | five transitions asserted in `chats/tests.rs`; the frozen text lists needs you and done, the spec chat ruled F8: README says so |
| Blind: `@finished` clear for `switch-client` is unpinned | low | wontfix | not probed: README says the hook is not covered where it was not probed |
| Blind: `rows::lacks` hardcodes `desktop`, `NAMES` is `#[cfg(test)]` while the docs call it the row's list, the templating order of `replace` | low | patch (wording), wontfix | AGENTS.md and the comments say a test pins the list; the tokens do not overlap and every output has a string pin |
| Blind: the Notify row has no note on the page (scopes differ) | low | wontfix | the popup is full (28 + 2 = 30, the spec chat's ruling: no raise); README explains |
| Blind, edge-case: `Chats.seen` never shrinks, renames churn | low | patch (bound), wontfix (churn) | at 4096 windows the table starts again (pinned); a rename is a parse and a compare |
| Blind: negative shell assertions pass vacuously on a slow machine | low | wontfix | waits are 2.5 to 3 s against a latency of 1 s, and every later count is absolute (`n + 1`), so a late call breaks the next stage |
| Edge-case: the bell's `2>/dev/null` came after the redirect that fails when the tty is gone | medium | patch | stderr first; string pin |
| Edge-case: `@finished` written for a chat that left done between the line and the `if` | medium | patch | the `if` asks `@claude` is `done`; string pin |
| Edge-case: a terminal that is only a control-mode client (`tmux -CC`) is no client for in view | low | wontfix | README Not seen |
| Edge-case: `desktop::watch` drops a child when `try_wait` fails | low | patch | kill and reap |
| Verification-gap: the wiring of `notify_send` in `Env::read` is unpinned | medium | patch | `tabrail-settings-test-more`: `desktop` with no tool on PATH says `needs notify-send`, with a stub on PATH it does not |
| Verification-gap: "nothing ran" of the hostile name cannot fail (the payload is cut before its `)`) | medium | patch | a second name, `#(echo>FILE)` of 29 characters, through all three deliveries, a file that must not exist |
| Advisor: the `run -C` loop's replies might come after the `tabrail-sync` marker and shift every later reply | high | probed, pinned | with two real clients and with none every generated block comes before the marker; `tabrail-notify-test` renames a tab after the messages and reads the sidebar; AGENTS.md says the `run -C` never takes `-b` |
| Advisor: `desktop::send` leaks the child if its watcher cannot start; `leave()` orphans a slow `notify-send` | low | patch, documented | reaped in that branch (the failure cannot be made, so untested); README Not seen |
| Advisor: the message to a client of another session is untested | medium | patch | the second-session step switches to `message` and reads the other session's window name on the outer client |
| Spec chat's mutants: removing the `#{P:}` loop around `@notify_done` or `@gate_wait` survives, as every test set both on the chat's active pane, where the window's own option reads them too | high | patch (pins) | `chats/tests/parse.rs` pins both loops in the format; `tabrail-notify-test-more` splits an inactive pane into a hidden tab: a mark there is one call, the done switch there silences the done note and the mark is written, the same done without the switch is one call |
| Spec chat's ABBA at 75 tabs: `idle=` +1.05% of a core (ruling: up to +0.2%); `hub=` 0.02 to 0.03%, so the cost is tmux evaluating the format for every window once a second | high | patch | bench of 75 windows of 4 panes on a throwaway server, the server's run time by `/proc/PID/schedstat` (exact ns): bare `@*` 0.05%, the old format 0.93%; the `#{L:}` loop in every window alone was 0.07, the `m/r:` on `@claude` and the regex in a `#{P:}` loop per pane the rest; a `#{?}` with the long text second, or its text behind `#{E:}`, gained nothing worth a global option. Now `#{?#{@claude},CHAT,PLAIN}` (a window with no chat is `WINDOW|0|||||`), the state compared and sent as `waiting`, `done` or `x`, the pane loops test the option before the regex, `@notify_done` is looked at only for a done chat, the clients loop only in the current window: 0.12% (no chat), 0.15% (10 chats), 0.22% (30). Harness: plain `idle=` base 0.72, branch 0.82; block base 0.75, branch 0.88. A departure, accepted by the spec chat: a window with no `@claude` is no chat to the hub, so a mark on its pane is no note, though the sidebar still draws its mark (the state hook that sets `@claude` runs on every tool call, so only a Claude without that hook is meant). Dropping a guard changes no behaviour, only time: the string pins in `chats/tests/parse.rs` kill those mutants |

## Verification

**Commands:**
- `cargo test`, `test/tabrail-notify-test`, `test/tabrail-shown-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.

## Verification record

Builder, 2026-12-28, tree as pushed. `cargo test --offline`: 742 passed in the binary's unit tests (+7 of the other target); `cargo build --release --offline` clean but for the one `legend` warning of `src/ci/open.rs` that was there. Matrix rows and what covers them: needs you (`chats/tests.rs`, `tabrail-notify-test` message, desktop and bell), done and its mark (`chats/tests.rs`, the notify test), in view (`chats/tests.rs`; the notify test, which also shows the loop compares the client's session with the window's: the second session), many sidebars (three sidebars, one hub, one call; a second session with a hub of its own, one call, the first hub did not repeat it), Notify off (`notify/tests.rs`, the notify test: no call, no bell, no message, the mark written all the same), hub start (a first sighting tells nothing: `chats/tests.rs`; a hub killed and restarted over a waiting chat tells nothing and tells the next change), no tool (`desktop::start`, `settings/tests/notify.rs`, `tabrail-settings-test-more` with and without a stub on PATH), blocked push (`@gate_wait` as the sidebar reads it: five values through live tmux).

Format rework (2026-12-29): `cargo test --offline` 742 + 7; notify 29 (with `-more`, which now has the inactive pane's three checks) and hub 11 on the new format, the groups file's hash the same; ABBA by `idle=` at 75 tabs, plain base 0.72 / branch 0.82 and block (`TABRAIL_AGENTS= CLAUDES=10 GATEWAIT=1`) base 0.75 / branch 0.88, `hub=` 0.02 to 0.03; ten mutants of the format's guards, loops, the state chain, the plain value and the clients loop killed by the string pins. Earlier run, before the rework: shell tests, one at a time, the groups file's hash `d42e44bd9c47` the same around each: notify 26 (with `-more`), settings 32 (the twelfth row and the `needs notify-send` wiring), hub 11, agents-block 22, dash-agents 37, split 15, jump 17, jump-pane 20, shown 17, perf-mem 16, args 11. Not run by me: perf (the spec chat's) and the other shell tests. Mutants of every pin on the real files (committed first, the files restored by `git checkout --`): 56 through `cargo test --offline --bin tabrail` (`mut-look4.py`: every row of `change`, each field of `parse`, the table's bound, the format's guards and order, the in-view expression, the delivery's mapping, the text, `clean`, `plan`'s mark, clear and the delivery read, every part of the message and bell commands, the three guards of mark and clear, the kill limit and the kill itself, the interception in `out.rs`, the row's key, list, `lacks` and note, the popup's `-h`), 54 killed and two that lived at first (a done with a mark that was there already; the control clients counted in view): pinned; one mutant that never ends the watch is killed by a hang (the runner has a timeout now); and 9 shell-only (`shmut-look4.py`: the subscription never sent, `Up::Chat` ignored, the regex without `merge`, with a count of 0, the done switch inverted, the kill variable renamed, the delivery read from no file, `notify-send` without `--`, the PATH lookup misspelt), all killed by real FAILs.

Probes on tmux 3.8, throwaway servers of their own: a subscription's baseline per window within a second of subscribing, a change within about a second, a value written again gives nothing, `@gate_wait` through a `#{P:}` loop; `session_attached` counts the hub's control client; `session_id` in a `#{L:}` loop is the window's, `client_session` the client's; `run -C` and `run -b` replies come before the `tabrail-sync` marker with two real clients and with none; a hostile window name through `#{l:#{=30:window_name}}` runs nothing; a BEL into a pane's tty fires `alert-bell`; `next-window` and `last-window` run `after-select-window`; a value is written raw (a newline in `@claude` ends the line). Cost of the subscription: with 75 windows and 3 splits, the tmux server used 3 ticks in 25 s with the hub subscribed and none without it (about 1.2 ms a second, 0.12% of a core); the ABBA is the spec chat's. Untested by anything: a real desktop's `notify-send` (a bus and a display in the server's environment), the sound of a real terminal's bell, a tmux before 3.2 (only the refused command's error is pinned), the branch where the hub cannot start the watcher thread for a `notify-send`. Frozen block (lines 14 to 44, both tags, 31 lines): sha256 prefix `01dd855d4d714e6b`, unchanged.
