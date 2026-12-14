---
id: SPEC-memory
companions:
  - cost-today.md
  - ../spec-performance/SPEC.md
  - ../../../README.md
  - ../../../AGENTS.md
sources: []
---

> **Canonical contract.** This SPEC and the files in `companions:` are the complete, preservation-validated contract for what to build, test, and validate. Source documents listed in frontmatter are for traceability — consult them only if you need narrative rationale or prose color this contract intentionally omits.

# tabrail stays lean in memory and fast at 75 tabs

## Why

Pain, for the one user of the sidebar: the VM has 16 GiB, 1.4 GiB free and no swap, and tabrail's share keeps growing. At 73 tabs its sidebars' tmux scrollback holds ~380 MiB of the tmux server's 557 MiB and heads for ~42 MiB per sidebar; the reader chat keeps a 141 MiB `claude` resident since 2026-11-24; one `tmux -C` client per sidebar and pre-upgrade bash slots add ~70 MiB, and since spec-todo-list every tab also runs a `tabrail-corner` bash: 74 of them hold 86 MiB (cost-today.md). Speed has no symptom the user names, but today's baseline at 50 tabs misses spec-performance: the reader bar takes 104 ms (limit 100), a Claude hook call 11.2 ms (limit 10), a switch 2.5× the 5-tab one. The connections do not cause the slow switch: story 6 removed them and the 75-tab switch stayed at 30 to 41 ms (cost-today.md, story 8).

## Capabilities

- **CAP-1**
  - **intent:** tabrail's panes (sidebars, slots, `tabrail-chat` as the reader) keep no tmux scrollback: not when shown again, resized, the bar grown, nor restored by resurrect with saved text.
  - **success:** After `tabrail-perf-test`'s switches at 75 tabs every sidebar's `history_size` is 0; on a throwaway server a resurrect save and restore leaves every sidebar and slot at 0 once drawn, and the saved pane contents of a sidebar are one screen at most.
- **CAP-2**
  - **intent:** `tabrail-tmux restart`, the go-live step, leaves no slot running bash and no scrollback in any slot; the reader and its conversation stay.
  - **success:** On a throwaway server whose slots run the pre-story-5 `tabrail-slot` (a waiting bash) and hold history, after `tabrail-tmux restart` no slot's process is `bash`, every slot's `history_size` is 0, every tab has its slot, and the reader keeps its pane id and process.
- **CAP-3**
  - **intent:** The reader chat holds no `claude` while idle: it ends after an idle limit with no turn running, and the next question continues the same conversation.
  - **success:** With the fake claude and a short idle limit, `tabrail-chat` has no claude child once the limit passes; the next question starts claude with `--resume` on the same session and its answer shows; a turn running longer than the limit is not cut.
- **CAP-4**
  - **intent:** tabrail's tmux control connections do not grow with tabs: hidden sidebars hold none of their own.
  - **success:** At 75 tabs on a throwaway server, at most one tabrail control-mode client per session (today one per sidebar), and tabrail's processes with their tmux clients at most 52 MiB PSS (`pss`, with the todo corners counted apart in `corner`; 79.6 MiB at 75 before, 51.6 with story 6's hub).
- **CAP-5**
  - **intent:** A tab switch and a Claude hook call at 75 tabs cost what they cost at 5.
  - **success:** `tabrail-perf-test 5 75`: the 75-tab switch median, also under hook calls, is at most 1.5× the 5-tab one, and a hook call at most 10 ms. Not met by story 6 (3.7×, 11.0 ms): story 8 finds the cause.
- **CAP-6**
  - **intent:** The reader bar reaches the new tab sooner.
  - **success:** `tabrail-perf-test 5 75`: reader median at most 50 ms at 75 tabs.
- **CAP-7**
  - **intent:** The speed test measures memory too.
  - **success:** `tabrail-perf-test 5 75` prints per tab count also the sidebars' history lines after its switches, the tmux server's RSS growth over them, the PSS of tabrail's processes and their tmux clients without the todo corners, the PSS of those corners apart, and tabrail's control-mode clients; it still leaves no server or file behind.

- **CAP-8**
  - **intent:** A todo corner costs a tab what a sidebar does: no bash of its own per tab.
  - **success:** At 75 tabs `corner` is at most 25 MiB (today 85.4 MiB, 1.2 MiB per `tabrail-corner run` against 0.24 MiB per sidebar), and the corner behaves as before: its small and grown block, keys, row menus and detail rows, `@corner_hide`, `@corner_on`, `@corner_at`, `@corner_big`, its place after a resize; `tabrail-corner-test` and its companions pass.

## Constraints

- Behaviour unchanged apart from CAP-2 and CAP-3: screens, clicks, menus, drag and ghosts, timers, widths, the reader bar and its conversation; every `tabrail-*-test` passes.
- spec-performance holds at 75 tabs: the sidebar shown redraws on every change and every second, one that becomes shown is current at once; switch at most 50 ms, reader at most 100 ms, hook at most 10 ms per call.
- Resurrect keeps restoring sidebars, slots and the reader. It saves a pane process's children: a sidebar's is its `tmux -C` client today, matched in vmConfig `@resurrect-processes` by `~attach-session -f ignore-size,no-output`; a sidebar with no child restores as a bare shell. vmConfig is a separate repo: `lde/` branch, commit, push, merge.
- Standard library only; files under 100 lines, and `control.rs`, `turn.rs`, `draw.rs`, `tabrail-tmux`, `tabrail-slot-test`, `chat.rs`, `view.rs` are at 96-100 already; tmux option and buffer names kept (AGENTS.md).
- Measured and verified on throwaway tmux servers only, one tabrail test at a time. The live server's RSS does not fall until it restarts (freed scrollback is reused by tmux), so memory is judged by history lines, growth and PSS, never by the live server's RSS.
- A speed claim is the median of three runs of `tabrail-perf-test 5 75`: single-run medians move by up to 37% between runs of one build, while `pss`, `corner`, `ctl` and `hist` repeat to within 0.2%. A run counts for a speed claim only if `tabrail-perf-test` printed no idle-halves warning on
stderr: under load it measures the machine, not the build (at load 8.4 a 5-tab hook call came out at
38.9 ms against 9.4-11.1 clean, and slower than the same run's 75-tab one), while its memory fields
hold (cost-today.md).
- `README.md` is the behaviour reference: its Fast bullet, the `tabrail-chat` bullet, `tabrail-tmux restart` and the Files table change with this work.

## Non-goals

- Claude Code sessions' memory (7 GiB) and the shells'; the tabs' own scrollback and `history-limit` (vmConfig).
- Lowering the live tmux server's RSS without a restart.
- Resurrect's settings: capturing pane contents stays on.
- Startup and restore speed, typing lag, the reader chat's answer speed while claude runs.
- New features or anything new on screen.

## Success signal

`tabrail-perf-test 5 75` on a throwaway server prints, at 75 tabs, sidebar history 0 after the switches, one tabrail control client, tabrail's processes and tmux clients at most 52 MiB PSS, the todo corners at most 25 MiB, a switch median at most 1.5× the 5-tab one, a hook call at most 10 ms and a reader median at most 50 ms; the chat's session test shows claude gone after the idle limit and the conversation resumed; `tabrail-tmux restart` on a server with old bash slots leaves none.

## Assumptions

- The reader chat's idle limit is 10 minutes; an idle stop shows nothing on screen, and claude starts again at the first key typed after it, so its start overlaps the typing.
- Targets set by the spec, not the user: 75 tabs (live 73), 52 MiB (story 6's hub as `tabrail-perf-test` measures it at 75 tabs after its 40 switches: sidebars 24.3, their named children for resurrect 8.4, slots 16.6, hub, its tmux client and the reader 2.2; an earlier 30 counted the sidebars and their clients and left out the slots, and a shown sidebar costs 0.32 MiB, a cold one 0.19), 1.5× (spec-performance's unmet ratio), 10 ms hook, 50 ms reader, 25 MiB corners (75 × the 0.24 MiB PSS of a Rust sidebar, plus room).
- One control client per session: the user runs one session.
- `tabrail-tmux restart` renews every slot, not only bash ones: an idle slot's restart is invisible.
