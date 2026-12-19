---
title: 'tabrail never marks a work pane as a sidebar'
type: 'bugfix'
created: '2026-12-19'
status: 'in-progress'
baseline_commit: '50f38add7188673da81985afedd02e31bbbb4e90'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-restore/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** `tabrail --version` (any unknown argument) prints nothing and falls through to sidebar mode: it sets `@sidebar 1` on the work pane it ran in, the tab vanishes from every sidebar, and the next `tabrail-tmux restart` respawns that pane as a sidebar and kills the shell in it (GitHub issue #96, comment).

**Approach:** An argument tabrail does not know prints a usage line to stderr and exits 2 before anything touches tmux or the terminal; `--version` and `--help` are known. A sidebar never starts in a window that already has a sidebar in another pane.

## Boundaries & Constraints

**Always:**
- The argument check is the first thing `main` does after the modes it already has (`--hub`, `--agents`, `--ci`, `--conn`, `--git`, `--corner`); a bare `tabrail` is the sidebar. `--version` prints `tabrail VERSION` (Cargo's `CARGO_PKG_VERSION`) and exits 0, `--help` prints the usage and exits 0, anything else prints `usage: tabrail [--version|--help]` plus the panel modes to stderr and exits 2. No `TMUX_PANE` is needed to get that far; no tmux call, no `stty`, no escape sequence is written before it.
- Sidebar mode asks tmux once, in the call that already reads the ids, whether another pane of its window has `@sidebar` set (a pane of the same id, a sidebar restarted in its own pane, does not count). If one does it prints one line to stderr and exits 2 without setting anything. A restored sidebar is the foreground job of a shell that resurrect typed into, and `tabrail-tmux ensure` waits for a restore to finish, so a restored sidebar is never the second one; a sidebar respawned by `restart` (`respawn-pane -k`) has no sibling either: both stay working (tests).
- Files under 100 lines (`main.rs` is at 96: move the argument check into a small `src/args.rs` with a unit-tested `classify`), README and AGENTS.md name the usage line and the rule, CHANGELOG line and `Check:` bullet (`tabrail --version` in a work pane prints a version and the tab stays a tab).
- Tests: `cargo test` for `classify` (no argument, each mode, `--version`, `--help`, an unknown flag, a mode with an extra argument unchanged as today); a tmux test on a throwaway server: `--version`, `--help` and `--nonsense` typed into a work pane leave `@sidebar` unset, the exit codes are 0, 0 and 2, `tabrail-tmux restart` afterwards leaves the pane a shell with its history; a bare `tabrail` typed into a work pane of a window that has its sidebar exits 2 and sets nothing; the real sidebar of that window is untouched; a killed sidebar's pane respawned by `ensure` and by `restart` is a sidebar again.

**Never:** repairing a pane already marked wrongly (the issue gives the repair), a change to `tabrail-tmux ensure`/`restart` beyond what a test shows is needed, refusing a bare `tabrail` by `pane_start_command` (a restored sidebar has none).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Version | `tabrail --version` in a work pane | one line, exit 0, nothing marked | N/A |
| Typo | `tabrail --verison` | usage on stderr, exit 2, nothing marked | N/A |
| Second sidebar | bare `tabrail` in a work pane, the window has a sidebar | one line on stderr, exit 2, nothing set | N/A |
| Own pane | the sidebar's pane is respawned | runs as a sidebar | N/A |
| No tmux | `TMUX_PANE` unset, `--version` | the version, exit 0 | N/A |

</frozen-after-approval>

## Code Map

- `src/main.rs` (96 lines: the mode dispatch :6-19, `TMUX_PANE` :27, the ids query :30, `@sidebar` set :43); `tabrail-tmux:60` (`split-window -hbf ... tabrail`) and `:76` (`respawn-pane -k ... tabrail`); `test/tabrail-ensure-test`, `tabrail-restore-test`, `tabrail-reader-test` (sidebars started and restored); `README.md`, `AGENTS.md`, `CHANGELOG.md`.

## Tasks & Acceptance

**Execution:**
- [ ] `src/args.rs` + `src/main.rs` -- `classify` and its use first in `main`
- [ ] `src/main.rs` -- the second-sidebar check in the ids query
- [ ] `test/tabrail-args-test` (new), unit tests -- the matrix
- [ ] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a work pane in a window with a sidebar, when `--version`, `--help`, an unknown flag or a bare `tabrail` is typed, then the pane is never marked `@sidebar` and `tabrail-tmux restart` leaves its shell alone.
- Given the change, when `tabrail-ensure-test`, `tabrail-restore-test`, `tabrail-reader-test`, `tabrail-hub-test` and the dashboard tests run, then no FAIL.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-args-test`, `tabrail-ensure-test`, `tabrail-restore-test`, `tabrail-reader-test`, `tabrail-hub-test`, then every `test/*-test`, one at a time -- expected: no FAIL.
