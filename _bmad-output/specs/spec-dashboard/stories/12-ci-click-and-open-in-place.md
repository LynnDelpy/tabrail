---
title: 'Click a CI run and open it in place'
type: 'feature'
created: '2026-12-18'
status: 'in-progress'
baseline_commit: '84226475a3ed08f5d0504feb3daaad9ae4337545'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** A click into a dashboard panel grows it to the whole page, and the CI panel drops clicks on its rows; Lynn does not want a panel to go full screen on a click and wants to open a run and see how far it is without a browser (SPEC CAP-12).

**Approach:** (1) A left press into any dashboard panel only gives it the keyboard and goes on to its program; it never resizes. (2) In the CI panel a click selects a row, a second click on it or Enter opens the run in place: its stages, one row each, refreshed while it runs; `l` shows the end of its log; Esc or `←` goes back. The stages and the log come from `@tabrail_ci_ctl` (`CMD detail URL`, `CMD log URL`), a command like the CI source; without it the open run shows what the source gave.

## Boundaries & Constraints

**Always:**
- **No click grows a panel.** `tabrail-mouse.tmux` (the `GROW`/`ROWS` formats and the `MouseDown1Pane` branch, :34-40) now does for a dashboard panel what it does for any pane: `select-pane -t =` and `send-keys -M -t =` (the press reaches the program); the grow key (Alt+o), the Ctrl+Space menu's `z` and the back mark/Esc stay the ways to grow and return. btop is only given the keyboard. The comment, README (:187, :222-223, `tabrail-mouse.tmux` table row), AGENTS.md and `dashboard-layout.md` are rewritten; the checks of `tabrail-dash-grow-test` and `-more` that a press grows a panel become "a press selects the panel and resizes nothing" (`window_layout` equal before and after), nothing else weakened.
- **Click on a CI row.** The panel maps the report's row to its list as `agents/select.rs:42-48` does (`row_at`, minus the grown bar). A click on a row selects it and gives the keyboard; a second click on the same row, when the panel held the keyboard before that click, opens it. The click that gave the keyboard never opens (the focus-in `ESC [ I` may arrive after the press: the panel decides by whether it held the keyboard when the press came). A click outside the rows (title, empty area, the last line) does nothing. Right press, release and motion are ignored (`ci.rs:69` clears clicks today).
- **Open run.** `Enter` or the second click replaces the list inside the panel (same size): the run's line on top, then its stages (`name`, state mark, time), the running one marked, the run's URL on the last row; `j`/`k`/arrows scroll when they do not fit; `l` shows the log's last lines instead (the tail that fits, `k`/`j` scroll up and down through what the command printed), `l` or Esc goes back to the stages; Esc or `←` from the stages goes back to the list, selection kept. A click on a stage row does nothing.
- **The command.** `@tabrail_ci_ctl` is read through the hub when a run is opened (as `ci/source.rs:63` reads its option). `detail URL` prints one stage per line, tab-separated `name, state, seconds` (state as the CI line format's: `running`, `queued`, `passed`, `failed`, `cancelled`; `running` is the current one), `log URL` prints the log's last lines. URL is the run's URL from the source line, passed as an argument, never joined into a shell string, and validated (`^https?://` and no control character, no space, no leading dash). Output capped at 4 MiB, control characters and escape sequences stripped from every line before it is drawn (a log holds ANSI colour and worse: strip whole CSI/OSC sequences, not only ESC).
- **Refresh.** While a run is open and shown: `detail` again every 5 s when the run is `running` or `queued` (once more when it ends), `log` the same while the log view is open, one command at a time, killed with its children when the view is left, the page hidden or the panel gone (these are reads: `ci/job.rs`'s kill-on-drop is right here); a failing or hanging command leaves the last stages with `stale` and an age (the CI panel's note), the time limit is 20 s. The list behind keeps refreshing from `@tabrail_ci`.
- **No `@tabrail_ci_ctl`:** the open run shows what the source gave (name, ref, stage, state, start and elapsed counted each second, URL), and `l` says `no @tabrail_ci_ctl (README)`.
- The grown CI panel opens a run the same way and shows more rows; nothing changes when it is grown.
- Files under 100 lines: `ci/screen.rs` is 96, `ci/select.rs` 52 (+ `toward` tests), `ci.rs` 89, `ci/source.rs` 88: the open view is new modules (`ci/open.rs`, `ci/open/…`), the stage parser, the log cleaner and the refresh job each in a file.
- README (the CI panel section, the mouse text), AGENTS.md (`@tabrail_ci_ctl`, the mouse rule), CHANGELOG.md line and a `Check:` bullet; tests on throwaway servers, a real mouse report only for a press (as `tabrail-dash-grow-test` sends it), keys for the rest, synthetic names only.

**Never:** a browser or `xdg-open`; a panel growing or any pane resizing on a click; control characters from a log on the screen; the command's output used as state of the list; a second tmux control client; a change to what `rerun`/`cancel` will be (story 13).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Press | a left press into CI (or any panel) | the panel holds the keyboard, `window_layout` unchanged | N/A |
| Select | a click on row 3 | `❯` on row 3 | click below the rows: nothing |
| Open | a second click on row 3, or Enter | the stages replace the list, running stage marked, URL last | the click that gave the keyboard does not open |
| Live | run running, page shown | stages refresh every 5 s, the mark moves, the time counts | command fails: last stages kept, `stale 2m` |
| Log | `l` in an open run | the log's end, ANSI stripped; refreshes while running | `no @tabrail_ci_ctl (README)` when unset |
| Back | Esc or `←` | log to stages to list, selection kept | N/A |
| Gone | the run leaves the list while open | the open view stays until Esc, marked `gone` | N/A |
| Hidden | page hidden | the command is killed, nothing starts | N/A |
| Grown | Alt+o with a run open | the same view with more rows; Alt+o back | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-mouse.tmux` :34-40 (`ROWS`, `GROW`, `MouseDown1Pane`: a press into a panel not grown selects it and runs `tabrail-dash grow` and goes no further, except into agents and connections holding the keyboard), `tabrail-dash-grow` (`grow` stays for the key and the menu), `src/grown.rs` (47: the back mark and Esc, `leave`), tests: `test/tabrail-dash-grow-test` (+ `-more`, `-conn`, `-edge`: the presses that grow), `tabrail-dash-test`, `-ci-test` (`grep -n '<0;' test/tabrail-dash-*` finds every real press).
- `src/ci.rs` (89: `run` :36-54, the turn :57-88, `t.clicks.clear()` :69), `ci/select.rs` (selection by id, `url` :11-13,36-39), `ci/screen.rs` (96: body = height-1, last row reserved :82, `+N more` :90, note/URL on the last row :55-68), `ci/source.rs` (:63 option read through the hub, `refresh` :31-43, `hide` :25-28), `ci/job.rs` (82: `Job::start` runs `timeout -k 1 LIMIT+3 sh -c` in its own group :27-29, output cap :11,35, `Drop` kills :75-79), `ci/parse.rs` (control characters stripped :6-8), `grown.rs`, `shown.rs`, `age.rs`.
- `agents/select.rs:42-48` -- click handling: `row_at(click.row - bar)`, `pick`, act. `input.rs:14-20` `Click { right, release, motion, col, row }`.
- Fake to copy: `test/tabrail-dash-ci-fake` (16 lines: `runs`, `log`, `hang`, `fail`, `partial` by files); a fake control command `test/tabrail-dash-ci-ctl-fake` (logs its arguments, prints stages from a file, a log with ANSI sequences and a `\e]0;title\a`, hang, fail) beside it.
- `~/Dev/vmConfig/tmux.conf:65-66` sets `@tabrail_ci`; `@tabrail_ci_ctl` is set there in story 13.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-mouse.tmux`, README/AGENTS/layout text, the grow tests: a press never grows.
- [ ] `src/ci/select.rs` (click → select/open request), new `src/ci/open.rs` (+ stage parser, log cleaner, refresh job, screen), `ci.rs`/`ci/screen.rs` hooks.
- [ ] `test/tabrail-dash-ci-ctl-fake`, `test/tabrail-dash-ci-open-test` (+ `-keys`, sourced), unit tests (parser, cleaner, click mapping), README, AGENTS.md, CHANGELOG.md.

**Acceptance Criteria:**
- Given a press into any dashboard panel, then it holds the keyboard and `window_layout` is unchanged; the grow key still grows it.
- Given the fake CI and control commands, then a click selects a row, a second click or Enter opens its stages (refreshed within 5 s while it runs, the mark moving), `l` shows the log with every escape stripped, Esc steps back to the list with the selection kept, and no browser or resize happens.
- Given the click that gave the keyboard, a click below the rows, a failing or hanging command, a hidden page and a run that leaves the list, then the matrix's behaviour.
- Given no `@tabrail_ci_ctl`, then the open run shows what the source gave and `l` says how to set it.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-dash-ci-open-test`, `tabrail-dash-ci-test`, `tabrail-dash-grow-test`, `tabrail-dash-agents-test`, `tabrail-dash-conn-test`, `tabrail-dash-test`, `tabrail-perf-test 5 75`, one at a time -- expected: no FAIL.
