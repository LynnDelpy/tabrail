---
title: "Reader chat lets claude go when idle"
type: 'feature'
created: '2026-12-07'
status: 'ready-for-dev'
baseline_commit: 'c9bb1d7b21963990218e6c762a6a2b0cd41f1bfb'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `tabrail-chat` starts its `claude -p` at once and keeps it for good: the live reader's Haiku has held 141 MiB PSS since 2026-11-24, though questions come rarely (SPEC CAP-3).

**Approach:** After 10 idle minutes (no turn running, no key typed) the chat ends its claude quietly. The first key typed after that starts claude again on the same conversation (`--resume <session>`, as after a crash), so its start-up overlaps the typing; Enter before it is ready waits as today.

## Boundaries & Constraints

**Always:**
- Nothing on screen for an idle stop: no dim line, the conversation and the input stay.
- The conversation continues: `--resume` on the session claude named; with no session named yet, the caller's own options again (their `--continue` included), never a new conversation.
- A running turn is never cut, however long; the limit counts from the turn's end or the last key.
- The limit comes from the environment (e.g. `TABRAIL_CHAT_IDLE` seconds, default 600; 0: never stop), so tests can shorten it.
- A crash or failed turn behaves as today (its dim line, restart at Enter).

**Never:** Change what the chat shows or its keys; stop claude while the bar has a turn running; test on the default socket.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Idle | answer done, limit passes | no claude child; screen unchanged | N/A |
| Next question | idle-stopped, key then Enter | claude started at the key with `--resume <its session>`; answer shows | start fails: today's dim line |
| Never asked | started with `--continue`, no question, limit passes | stopped; next start uses `--continue` again | N/A |
| Long turn | turn runs past the limit | not stopped; limit counts from its end | N/A |
| Typing | keys arrive within the limit | not stopped | N/A |
| Off | `TABRAIL_CHAT_IDLE=0` | never stopped | N/A |

</frozen-after-approval>

## Code Map

- `src/chat/session.rs` -- claude across processes: `start` (drops the old one on a thread), `ask`, `heard` (drops events of a replaced process by `gen`; an `Exit` before the session was named forgets the id and starts new); 82 lines.
- `src/chat/chat.rs` -- `new` starts claude at once, `key`, `send`, `claude` events, `failed`; 99 lines.
- `src/chat/main.rs` -- loop wakes every 200 ms (`recv_timeout`): a place to check the limit; 85 lines.
- `src/chat/claude.rs` -- the process, `kill` on drop.
- `tabrail-chat-session-test`, `tabrail-chat-fake`, `tabrail-chat-test-lib` -- fake claude logs args, pids and input.
- `README.md` -- the `tabrail-chat` bullet.

## Tasks & Acceptance

**Execution:**
- [ ] `src/chat/session.rs` (or a new `idle.rs`) -- quiet stop: the stopped process's `Exit` must not reach `heard` as a crash, nor forget the session.
- [ ] `src/chat/chat.rs` / `main.rs` -- last activity, the limit check, start at the first key after a stop; split a file rather than pass 100 lines.
- [ ] `tabrail-chat-session-test` or a new test -- the matrix with `TABRAIL_CHAT_IDLE=2`.
- [ ] `README.md` -- the bullet: claude ends after 10 idle minutes and starts again at the next key.

**Acceptance Criteria:**
- Given the fake claude and `TABRAIL_CHAT_IDLE=2`, when an answer ends and 3 s pass, then the fake's pid is gone and the rows are unchanged.
- Given that, when a key and a question follow, then the fake's last args end in `--resume <its session>` and the answer shows.
- Given `tabrail-chat-test`, `tabrail-chat-session-test`, `tabrail-bar-test`, then all pass.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- `./tabrail-chat-session-test`, `./tabrail-chat-test`, `./tabrail-bar-test`, one at a time -- expected: no FAIL.

**Manual checks (if no CLI):**
- Live, after the user restarts the reader pane: `pgrep -P $(pgrep -x tabrail-chat) claude` prints nothing 10 minutes after the last answer.
