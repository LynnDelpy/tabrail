---
title: 'tabrail never marks a work pane as a sidebar'
type: 'bugfix'
created: '2026-12-19'
status: 'done'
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
- [x] `src/args.rs` + `src/main.rs` -- `classify` and its use first in `main`
- [x] `src/main.rs` -- the second-sidebar check in the ids query
- [x] `test/tabrail-args-test` (new), unit tests -- the matrix
- [x] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given a work pane in a window with a sidebar, when `--version`, `--help`, an unknown flag or a bare `tabrail` is typed, then the pane is never marked `@sidebar` and `tabrail-tmux restart` leaves its shell alone.
- Given the change, when `tabrail-ensure-test`, `tabrail-restore-test`, `tabrail-reader-test`, `tabrail-hub-test` and the dashboard tests run, then no FAIL.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-args-test`, `tabrail-ensure-test`, `tabrail-restore-test`, `tabrail-reader-test`, `tabrail-hub-test`, then every `test/*-test`, one at a time -- expected: no FAIL. `tabrail-slot-test` and `tabrail-dash-test` (with `-save`/`-restore`) are the ones that restore sidebars through resurrect, typed bare into shells: they, not the stand-in restores of `ensure-test` and `restore-test`, are what a refused restored sidebar would fail.

## Implementation Notes

- **The change:** `src/args.rs` (75 lines, `classify`, `answer`, `rival`, `refuse`, `say`; 6 unit tests in `src/args/tests.rs`) is the first thing `main` calls, before `TMUX_PANE`, `stty` or any escape sequence: `--version` prints `tabrail VERSION` (Cargo's), `--help` the usage, an unknown argument the usage on stderr and exit 2; a mode with an extra argument stays as it was (`--hub` needs exactly two). `src/main.rs` (99 lines) asks the ids `tmux display` that it already made for `#{P:#{?#{@sidebar},#{pane_id} ,}}` and exits 2 with one stderr line when a pane other than its own is marked: nothing is set, nothing drawn.
- **The test** `test/tabrail-args-test` (socket label `ax`, 11 checks) was run first on the release tip: 8 fail, among them the bug itself (`@sidebar` 1 on the work pane, title `sidebar`, two sidebars, the work pane's shell killed by `restart`). With only the `rival` check switched off the second-sidebar, restart and ensure checks fail and the rest pass: each check can fail.
- **A restored sidebar is never refused** because the rule is "another pane of this window has `@sidebar`", never `pane_start_command`: a bare `tabrail` typed into a shell pane of a window without a sidebar (a restore's form, an empty start command) is the sidebar (a check of its own), and so is the pane `restart` respawns (its own pane id is left out of the query).
- **Limits, documented, not fixed (the story forbids changing `ensure`/`restart`):** (1) `tabrail-tmux restart` on a window that already has two panes marked `@sidebar` (what the old bug left on a live server) makes the two sidebars refuse each other and the survivor is chance: the README and the CHANGELOG go-live line say to mend the wrongly marked pane first (`tmux set -pu ...; respawn-pane -k ...`). (2) `ensure` waits for the restore to finish and then a fixed 2 s: a restored shell that is slower than that to run `tabrail` finds `ensure`'s new sidebar, refuses and stays a shell (before, two sidebars). (3) The check and the mark are two tmux calls, so two sidebars started in the same instant can both pass; `ensure` runs under its flock, so only a pair started by hand does. (4) A bare `tabrail` typed into a tab whose sidebar is gone starts one, as it did.
- **What the story got loose:** the frozen text says `ensure` respawns the pane; it splits a new one (`respawn-pane` is `restart`'s): both are tested.
- **Verification:** `cargo test` 372 + 7 (the 6 new `args` tests included); `test/tabrail-args-test` 11 ok (release tip: 8 fail; with the `rival` check off: 4 fail); the 43 other tests one at a time (`restore-test` 11, `dash-test` 35, `ensure-test` 3, `reader-test` 34, `slot-test` 33, `hub-test` 11, `hub-continuum-test` 7 among them), every one rc 0 with no FAIL and her groups file's hash `d42e44bd9c47` unchanged around each; `tabrail-perf-test 5 75` alternated head, base, base, head: the 75-tab switch 28 and 29 ms against 28 and 27 ms, idle 0.70%, `ctl=1`.

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `println!` of a two-line usage is two writes: `--help \| head -1` can panic on EPIPE and exit 101 (blind: medium) | medium | patch | `say` writes each message once and ignores the error; a unit test with a closed writer |
| test helpers `type` and `screen` shadow builtins; `-gt 3` line count brittle; the history count matched typed command lines too (blind: low) | low | patch | `typein`, `scr`, `-gt 1`, a regex of the output lines only |
| a pane already marked wrongly breaks the new rule at the first `restart` (blind, gap: medium) | medium | document | repair first, in the README and the CHANGELOG go-live line; the story forbids changing `restart` |
| the restored-sidebar form (empty start command) was asserted nowhere (gap: high) | high | patch | a check: a bare `tabrail` into a shell pane of a window without a sidebar is the sidebar |
| the named tests cannot fail on this change; the restores through resurrect are `slot-test` and `dash-test` (gap: high) | high | patch | both named in Verification; run with the rest |
| "exits 2 without setting anything", "nothing written before" were not asserted (gap: medium) | medium | patch | the pane title, mouse and cursor flags before and after; no logging `tmux` stand-in (the order is one place, `main`) |
| the sidebar's untouched state was only "alive and drawing" (gap: low) | low | patch | its `pane_pid` before and after |
| the version, the usage text and the stream were matched loosely; AGENTS.md lacked the usage line (gap: low) | low | patch | `tabrail VERSION` from `Cargo.toml`, both usage lines, stderr only, the line in AGENTS.md |
| socket label `ag` is also `tabrail-dash-agents-test`'s (gap: low) | low | patch | `ax` |
| unit tests covered extra arguments of two modes only (gap: low) | low | patch | all four panel modes, `--version x`, `--help x` |
| a restore slower than `ensure`'s 2 s leaves a refused sidebar (gap: medium) | medium | document | the limit above; testing it needs a change of `ensure` |
| `restart` with two marked panes is chance (gap: medium-low) | medium-low | document | the limit above; repair first |
