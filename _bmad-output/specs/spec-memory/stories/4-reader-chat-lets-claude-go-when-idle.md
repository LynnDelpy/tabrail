---
title: "Reader chat lets claude go when idle"
type: 'feature'
created: '2026-12-07'
status: 'done'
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
- `test/tabrail-chat-session-test`, `test/tabrail-chat-fake`, `test/tabrail-chat-test-lib` -- fake claude logs args, pids and input.
- `README.md` -- the `tabrail-chat` bullet.

## Tasks & Acceptance

**Execution:**
- [x] `src/chat/session.rs` (or a new `idle.rs`) -- quiet stop: the stopped process's `Exit` must not reach `heard` as a crash, nor forget the session.
- [x] `src/chat/chat.rs` / `main.rs` -- last activity, the limit check, start at the first key after a stop; split a file rather than pass 100 lines.
- [x] `test/tabrail-chat-session-test` or a new test -- the matrix with `TABRAIL_CHAT_IDLE=2`.
- [x] `README.md` -- the bullet: claude ends after 10 idle minutes and starts again at the next key.

**Acceptance Criteria:**
- Given the fake claude and `TABRAIL_CHAT_IDLE=2`, when an answer ends and 3 s pass, then the fake's pid is gone and the rows are unchanged.
- Given that, when a key and a question follow, then the fake's last args end in `--resume <its session>` and the answer shows.
- Given `test/tabrail-chat-test`, `test/tabrail-chat-session-test`, `test/tabrail-bar-test`, then all pass.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- `./test/tabrail-chat-session-test`, `./test/tabrail-chat-test`, `./test/tabrail-bar-test`, one at a time -- expected: no FAIL.

**Manual checks (if no CLI):**
- Live, after the user restarts the reader pane: `pgrep -P $(pgrep -x tabrail-chat) claude` prints nothing 10 minutes after the last answer.

## Implementation Notes

- The quiet stop reuses the generation `heard` already drops events by: `stop()` takes the process,
  drops it on a thread as `start()` does, and bumps `gen`, so everything the old process still says
  arrives stamped with a generation that no longer exists.
- **The generation bump is not what makes the stop silent, and finding that out was the useful part.**
  `ended = true` is what silences it, because `failed()` writes its dim line only when `!ended`. The
  bump is what keeps an *unnamed* process's `Exit` from forgetting the conversation
  (`heard`'s `(true, Out::Exit(_)) if !self.named` clears the id and asks for a new conversation).
  The obvious mutation -- drop the bump -- passed every shell check, because the fake claude names a
  session at init as claude does, so the unnamed path cannot be reached from a shell test at all.
  `src/chat/session/tests.rs` now pins it directly and fails on that mutation.
- The limit is checked in `frame()`, which the loop already calls every pass and which already has
  side effects of its own (`bar.fit` resizes the pane). So there is no new public method on `Chat`,
  and `main.rs` needed no change beyond declaring the two modules.
- `Idle` went into its own file rather than into `session.rs`, which the story offered first:
  `session.rs` with `stop`, `tick` and `woke` was already 111 lines, so `options()` moved out to
  `opts.rs` (a pure function with its own job: the options a restart is given). Final sizes --
  `chat.rs` 99, `session.rs` 99, `idle.rs` 50, `opts.rs` 18, `main.rs` 87, every one under 100.
- `chat.rs` paid exactly two lines, the key wake and the tick, and funded them by reflowing
  `failed()`'s two-line guard into one, in the style `status.rs` and `draw.rs` already use. The
  turn-end clock reset folded into `heard`'s match, so the event arm in `chat.rs` is untouched.
- Mutations, each reverted after: no tick at all fails 2 checks, a key that does not start claude
  again fails 1, and `stop()` without the generation bump fails the new unit test (and nothing else,
  which is why that test exists).

## One matrix row cannot be produced as written

"Never asked: started with `--continue`, no question, limit passes -> stopped; next start uses
`--continue` again." Under `-p --input-format stream-json` claude reports its session id in the
`system`/`init` line at start-up, before any question, and the fake does the same
(`test/tabrail-chat-fake:24`). So `id` is set before a question is ever asked, and the restart uses
`--resume <that id>` -- which is what the Boundaries ask for in the same frozen block: "`--resume` on
the session claude named; with no session named yet, the caller's own options again". The row's
expectation only holds in the sub-case where nothing has been named, and that case is already covered
by the existing `noresume` check, where claude ends before naming a session and the next Enter starts
a new conversation. Implemented to the Boundaries and flagged here rather than asserting something
the matrix does not say; nothing in the code decides this, it is what claude reports and when.

## Left for Lynn

Live, after the reader pane restarts with this build:
`pgrep -P $(pgrep -x tabrail-chat) claude` prints nothing ten minutes after the last answer, and the
next key typed in the bar starts one again. The live reader's Haiku has held 141 MiB since
2026-11-24.
