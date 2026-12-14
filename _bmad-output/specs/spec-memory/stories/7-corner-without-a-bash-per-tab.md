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
- **Resurrect: the matrix's two claims hold; the Boundary "a corner restored tiled still closes its pane" never
  reached a real restore, on main either.** Read from real saves: resurrect records a corner pane with an
  **empty command** (`pane_command` `tabrail-corner` here, `bash` on main, the command field empty on both),
  because the program is the pane's only process; so no `@resurrect-processes` entry can match it, the
  README's `~tabrail-corner->` included, and nothing types `tabrail-corner run` into the restored shell.
  The program does close a pane it finds tiled (`tabrail-corner-test-fit` runs it in one). What a restore
  leaves varies: main's bash corner left a tab without a corner and a bare tiled shell in 2 of 2 valid runs
  (a third died at its start, see below); this branch in 1 of 6 runs of the same test, and `ensure` ran after
  every one of them. `test/tabrail-corner-restore-test` asserts the matrix's two claims only (every tab
  one floating corner, none tiled) and passes 3 of 3 back to back. It does not assert a pane count: with
  the saved reader's shell as the one allowed extra, that check passed 1 of 6 back to back, so it
  would be a flake. The README says what resurrect really saves. A child `sleep` named like the corner would
  let the entry work, as the sidebar's does (story 6), for about 0.11 MiB a tab (about 8 MiB at 75,
  unmeasured here) and a corner entry in vmConfig, which has none today: Lynn's to ask for.
- **The "failure from the first check" was found, and fixed twice.** A test started right after another on
  the same socket name met the previous server still exiting ("server exited unexpectedly"): `kill-server`
  returns before the server has gone. Reproduced with back-to-back runs of the new test. The lib's cleanup
  first waited for the sockets to go, which AGENTS.md says is no liveness check (a killed server leaves its
  file); it now waits for the two servers' pids (a commit of its own).
- **A pull without a build.** The old binary has no `--corner`, and `exec`ing it would make a sidebar of the
  corner pane. `tabrail-corner run` starts nothing if the binary is older than `src/corner.rs`
  (no fork); tested with a fake install and a control. `tabrail-tmux restart` still replaces the live
  bash corners, as it does for every update.
- **`ensure` asks a corner to fit only where it was fitted to other widths** (`@corner_at` against the
  window and sidebar widths, as the hooks decide), so the watcher's run on a list change does not poke 75
  corners that have already redrawn from the file's time.

## Measured

Three runs of `tabrail-perf-test 5 75` on this branch (off main, so without story 6), 563, 569 and 565 s,
exit 0, nothing on stderr (no idle-halves warning), one-minute load at start 4.71, 6.19 and 1.18:

```
                  5 tabs                            75 tabs
corner MiB        1.7 / 1.7 / 1.7                   15.1 / 15.1 / 15.2     (85.4 before; the AC: 25)
pss MiB           6.0 / 6.0 / 6.0                   79.1 / 79.1 / 79.2     (78.6 before)
switch ms         13 / 11 / 9                       34 / 37 / 35
hook ms           14.7 / 11.3 / 10.2                13.5 / 13.9 / 13.3
reader ms         114 / 105 / 93                    149 / 146 / 143        (main without story 5)
```

- **`corner` is 15.1 MiB at 75 tabs, 0.20 a corner, against 85.4.** The speed figures are main's, not
  this story's: the corner did not move them.
- **`pss` stays within 2 MiB of story 6's figure.** On this branch alone it is 79.1 against main's 78.6.
  On a throwaway merge of this branch with story 6 (scratch worktree, conflicts in `src/main.rs` and
  `AGENTS.md` resolved by keeping both; one run, load at start 2.32, nothing on stderr): `pss` 53.2 MiB
  against story 6's 51.6, so +1.6 (the cause of the 1.6 is not measured), `corner` 14.8, `ctl=1`.
- Tests, one at a time on the final build: `tabrail-corner-test` 55 (its `-fit` part now 56 with the
  guard), `tabrail-todo-test` 32, `tabrail-bar-test` 26, `tabrail-hist-test` 12, `tabrail-corner-restore-test` 3.

## Left for Lynn

`git pull --ff-only && cargo build --release --offline && ./tabrail-tmux restart` in `~/Dev/tabrail`, in
that order: restart is what replaces the 74 bash corners with the binary's (`pgrep -fc 'bash .*tabrail-corner'`
should print 0 afterwards). This branch and story 6 (#75) change the top of `main()` in `src/main.rs`
and the pitfall list of `AGENTS.md` at the same places: whichever merges second resolves both by keeping
both sides (the `--corner` check reads `args`, which #75 collects first).
