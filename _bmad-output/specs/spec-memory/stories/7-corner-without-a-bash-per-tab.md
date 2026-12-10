---
title: 'The todo corner without a bash per tab'
type: 'refactor'
created: '2026-12-10'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-memory/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-memory/cost-today.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Every tab holds a `tabrail-corner run` bash with its five sourced files: 74 of them hold 86 MiB PSS, 1.2 MiB each, against 0.24 MiB for a Rust sidebar. Since spec-todo-list that is tabrail's largest per-tab cost, larger than the 38 MiB of control clients story 6 removes (SPEC CAP-8, cost-today.md).

**Approach:** A corner pane holds no bash of its own. Either the pane runs the `tabrail` binary in a corner mode, as the sidebar does, or it waits as a plain sleep (`tabrail-slot`'s shape) while one process per tmux server draws it and takes its keys. The tmux side of `tabrail-corner` (`ensure`, `watch`, `toggle`, `restart`, `fit`) stays bash and keeps its interface.

## Boundaries & Constraints

**Always:**
- On screen exactly as today: the small block (three items, the rest counted, dim but for level marker and tag), the grown block with its detail rows, row menus, the cut before the tag, Catppuccin Mocha, one locale for the column widths.
- The same keys and mouse in a grown corner, the same growing and shrinking, and the pane's size and top-right place after a resize (`@corner_at`).
- The tmux options and buffer names stay (AGENTS.md): `@corner`, `@corner_big`, `@corner_hide`, `@corner_on`, `@corner_at`, `@tabrail_todo`; a corner never sets `@sidebar`, never changes the active pane, and a tab's own panes still skip it.
- The list stays the user's: the corner reads it and does what it does today, nothing more.
- No tmux call and no fork while nothing changes, as the bash does now (fifo tick, `-nt` against the stamp).
- A corner restored tiled by resurrect still closes its pane; a corner keeps no scrollback (story 2).
- Tests only with `XDG_STATE_HOME` on a temp dir and `TMUX` on a throwaway server, as `test/tabrail-corner-test` and `test/tabrail-todo-test` do, never bare.

**Never:** Change what the corner shows or its keys; a crate; one process drawing two tabs' corners into one pane; test on the default socket or run two tabrail tests at once.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| 75 tabs | `tabrail-perf-test 5 75` | `corner` at most 25 MiB, `pss` unchanged within noise | N/A |
| Small corner | list with items, no click | today's block, same columns | list unreadable: the block it has stays |
| Grown corner | click in, keys, detail rows | as today | N/A |
| Hidden | prefix t (`@corner_hide`), then again | corners gone, then back | N/A |
| Resize | window resized, sidebar border dragged | corner back in the top-right, `@corner_at` as today | N/A |
| Restore | resurrect save, kill-server, restore | one corner per tab that should have one, none tiled | a tiled one closes itself |
| List changes | item added while corners are up | every corner follows within a second | file gone: the empty list |
| Empty list | nothing open | no corner pane, the watcher waits | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-corner` -- `ensure`, `toggle`, `restart`, `run`, `watch`, the `RUN` folder rules; 99 lines.
- `tabrail-corner-run` -- the pane program's loop and the server's watcher; 58 lines.
- `tabrail-corner-keys` (100), `tabrail-corner-item` (98) -- the grown corner's keys and what they do.
- `tabrail-corner-draw` (94), `tabrail-corner-big` (84) -- small block, grown block, `fit`, `menus`.
- `src/main.rs`, `src/program.rs` -- how the binary picks its job today; `src/draw.rs`, `src/menu.rs` -- the sidebar's drawing and its menu files (same `RUN` folder).
- `test/tabrail-corner-test` (97), `-test-big` (84), `-test-edit` (53), `-test-fit` (40); `test/tabrail-todo-test`.
- `test/tabrail-perf-test-mem` -- the `corner` field (story 1); `README.md` Files table and corner bullets.

## Tasks & Acceptance

**Execution:**
- [ ] decide the route (binary mode or one drawer per server) and record why in Implementation Notes before writing code.
- [ ] the corner's drawing and keys out of the per-tab bash; files split by job, none over 100 lines.
- [ ] `tabrail-corner` keeps its interface for `tabrail.tmux`, `tabrail-tmux` and the bindings.
- [ ] tests -- the matrix rows; the existing corner and todo tests still pass unchanged in what they assert.
- [ ] `README.md` -- the corner bullets and the Files table.

**Acceptance Criteria:**
- Given three runs of `tabrail-perf-test 5 75`, then `corner` is at most 25 MiB in each and `pss` stays within 2 MiB of story 6's figure.
- Given `test/tabrail-corner-test`, `test/tabrail-corner-test-big`, `test/tabrail-corner-test-edit`, `test/tabrail-corner-test-fit`, `test/tabrail-todo-test`, `test/tabrail-bar-test`, run one at a time, then all pass.
- Given a throwaway server with a resurrect save and restore, then every tab that should have a corner has exactly one and none is tiled.

## Design Notes

Two routes, both inside the AC. A corner mode of the binary: ~530 lines of bash to port, 0.24 MiB per tab, the sidebar's own drawing and menu code to reuse. One drawer per server: the bash logic stays in one process and a corner pane waits as a plain sleep, so ~1.2 MiB plus ~0.1 MiB per sleeping pane, but the drawer must write to each pane's `#{pane_tty}` and read the grown corner's keys from it, which nothing in tabrail does yet, and it must survive the pane being killed under it. Measure the route's own cost before porting everything.

## Verification

**Commands:**
- `cargo build --release --offline` -- expected: no warnings.
- every corner and todo test, one at a time, then three `./test/tabrail-perf-test 5 75` -- expected: no FAIL; `corner` as in the ACs.
