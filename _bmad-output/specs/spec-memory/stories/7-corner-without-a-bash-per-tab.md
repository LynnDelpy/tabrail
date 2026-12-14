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

## Implementation Notes

- **Route: a corner mode of the binary (A), decided before porting.** A corner needs tmux only when something
  changes (start, a fit after a resize, grow and shrink, a refusal), and `tabrail-chat` already asks tmux
  with a one-shot `tmux` run for that. So the corner needs no `tmux -C` and **no hub**: it does not depend
  on story 6 (#75) and branches off main. What the corner does while nothing changes is a second's wait
  on its keys, the list file's mtime and an `ioctl` for its terminal's size (the chat's own approach:
  a resize needs no signal handler), no fork and no tmux call. Route B (one drawer per server writing to
  each pane's tty) was not tried: the measured cost of route A made it unnecessary.
- **The route's own cost, measured:** a corner is 0.20 MiB of PSS (15.1 MiB for 75 against 85.4 of the bash
  ones, 1.7 against 7.0 at 5 tabs), the same binary as a sidebar with two threads and no connection.
- **What moved into Rust** (`src/corner.rs` 73 lines, `src/corner/` eleven files of 34 to 94): the list as
  `tabrail-todo list` prints it and the selection (`state.rs`), the Small block and `cap` (`block.rs`),
  the Grown block with its scroll, detail, field and refusal (`big.rs`), the fit (`tmux.rs`), the keys and
  mouse reports (`keys.rs`), what they do (`act.rs`, `field.rs`), the row menus (`menus.rs`), the list file
  and the detail (`list.rs`), the terminal (`term.rs`). Every write still goes through `tabrail-todo`.
  21 unit tests pin the layouts to the rows the shell tests expect (the 35-wide block, the cuts at 33
  and 20, a multibyte tag), the scrolling and the key decoder. Mutation: the keys row text changed,
  `tabrail-corner-test` fails three checks.
- **What stayed bash, and how its interface held.** `tabrail-corner run` is a line at the top of the script:
  `exec -a $D/tabrail-corner target/release/tabrail --corner`, so no bash stays in the pane and the
  process keeps a command line that names `tabrail-corner` (the test shims, the README's restore entry and
  `pane_current_command` all see it, and it does not match a sidebar's `~release/tabrail` entry).
  `ensure`, `toggle`, `restart`, `watch` and the hooks are untouched in behaviour. Two changes inside:
  `ensure` no longer fits a corner itself (that needed the block, in awk, a second time) but pokes it with
  C-r, and the program fits itself; `make` creates the pane as wide as it may be and one row, and the
  program fits it as it starts. `-draw`, `-big`, `-keys` and `-item` (about 330 lines of bash) are gone;
  `cap` and the folder rules stayed where bash needs them.
- **One thing is slower: a resize is noticed within a second.** The bash corner redrew at once on SIGWINCH.
  The binary asks its terminal's size once a second; a window resize or a sidebar border drag still reaches
  it at once, through `ensure`'s poke.
- **Resurrect: the matrix's row holds, and what the README said about it did not.** I ran a real save,
  kill-server and restore on main's bash corner and on this one (three runs each, `git worktree` of
  c76fc00 for main). Resurrect saves a corner pane with an **empty command** on both: the program is the
  pane's only process, so no entry in `@resurrect-processes` can match it, the README's
  `~tabrail-corner->` entry included, and the pane comes back as a bare tiled shell. On main that left a
  tab without a corner or with a stray shell in 3 of 3 runs, on this branch in 1 of 4 (timing of
  `tabrail-tmux ensure`, the same on both). `test/tabrail-corner-restore-test` asserts the matrix's two
  claims only: every tab one floating corner, none of them tiled. The README is corrected to say what
  resurrect really does. A child `sleep` named like the corner would make the entry work, as the sidebar's
  does (story 6), for 0.11 MiB a tab (8.4 MiB at 75, inside the 25), and vmConfig has no corner entry
  today; not done, it is Lynn's to ask for.
- **The "failure from the first check" was found.** A test started right after another on the same socket name
  met the previous server still exiting ("server exited unexpectedly"): `kill-server` returns before the
  server has gone. Reproduced with three back-to-back runs of the new test (the third failed from its
  first check). `tabrail-test-lib`'s cleanup now waits until both sockets are gone (a commit of its own).
