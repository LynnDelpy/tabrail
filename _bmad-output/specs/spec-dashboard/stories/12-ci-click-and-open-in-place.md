---
title: 'Click a CI run and open it in place'
type: 'feature'
created: '2026-12-18'
status: 'done'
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
- [x] `tabrail-mouse.tmux`, README/AGENTS/layout text, the grow tests: a press never grows.
- [x] `src/ci/select.rs` (click → select/open request), new `src/ci/open.rs` (+ stage parser, log cleaner, refresh job, screen), `ci.rs`/`ci/screen.rs` hooks.
- [x] `test/tabrail-dash-ci-ctl-fake`, `test/tabrail-dash-ci-open-test` (+ `-keys`, sourced), unit tests (parser, cleaner, click mapping), README, AGENTS.md, CHANGELOG.md.

**Acceptance Criteria:**
- Given a press into any dashboard panel, then it holds the keyboard and `window_layout` is unchanged; the grow key still grows it.
- Given the fake CI and control commands, then a click selects a row, a second click or Enter opens its stages (refreshed within 5 s while it runs, the mark moving), `l` shows the log with every escape stripped, Esc steps back to the list with the selection kept, and no browser or resize happens.
- Given the click that gave the keyboard, a click below the rows, a failing or hanging command, a hidden page and a run that leaves the list, then the matrix's behaviour.
- Given no `@tabrail_ci_ctl`, then the open run shows what the source gave and `l` says how to set it.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-dash-ci-open-test`, `tabrail-dash-ci-test`, `tabrail-dash-grow-test`, `tabrail-dash-agents-test`, `tabrail-dash-conn-test`, `tabrail-dash-test`, `tabrail-perf-test 5 75`, one at a time -- expected: no FAIL.

## Implementation Notes

- **Process:** implemented inline on the release tip with story 9's branch merged locally (the open view needs `Key::Char` for `l`; the release merge after #90 made that a no-op), written while the peer's review run of #90 held every test; three read-only reviewers (blind, edge-case, verification-gap) on one diff, no test by them, every test after "review run done".
- **A press:** `tabrail-mouse.tmux` `MouseDown1Pane` is `select-pane` and `send-keys -M`, except for the system panel, which only gets `select-pane`; `SecondClick1Pane` and `TripleClick1Pane` leave btop out the same way (they still sent it a press). The GROW and ROWS formats are gone. `tabrail-dash-grow`'s `grow` stays for Alt+o and the menu: a press into another panel's strip moves the keyboard there and the page stays as it is (Alt+o or Alt+e give it back); the grow tests say so.
- **Which press gave the keyboard (`control/focus.rs`, `Click.with_in`):** the spec leaves the order of the press and the focus-in open. The first draft judged by time since the focus-in was *processed* (400 ms), which let a slow turn open the run on that press and ate a fast second click (reviewers, high). `Tmux::keep` now marks the press by the order they *arrived* in (the focus-in just before it, or just after it while the press still waits in `clicks`); `Select::press` opens when `has && !with_in` and the row is the selected one. A row the keys selected opens on its first press (the mark is on it): README says "a second click on the selected row".
- **The open view** is `ci/open.rs` (state, tick), `open/read.rs` (the option's words through the hub, `due`, `start`, `settle`), `open/keys.rs`, `open/screen.rs`, `open/stage.rs`, `open/clean.rs` (whole CSI, OSC, DCS and string sequences, C1 forms and control characters out of every line; an unfinished sequence ends with its line); `ci/select/press.rs`, `ci/turn.rs`. The reads are `ci/job.rs` jobs (`Job::argv`: `timeout -k 1 LIMIT PROGRAM ARGS…`, own group, kill on drop): `src/ctl/` is story 13's.
- **`ci/job.rs` answers at the command's end:** it read to the end of the stream, so a process the command left holding stdout (an ssh master) stalled it to the 20 s limit, again every 5 s (reviewers, medium). Now the answer comes at exit, or 300 ms after it if the stream is held; the group is TERMed then.
- **Esc:** `grown::leave` strips every Esc, so `Select::esc` turns it into `Key::Char(ESC)` while a run is open and the page is not grown; in a grown panel Esc is the page's and `←` goes back (documented; the spec's "Esc or ←" read with AGENTS' rule that Esc leaves a grown page).
- **Reads:** every 5 s while the run runs or queues; once more at once when it ends (also when it ends while a read runs); a run that is over is tried three times if its read keeps failing; the log stands still while scrolled back; a view change kills the read in flight and keeps the schedule; a clock that steps back is corrected. `Out::Done` carries no exit code: a failing `@tabrail_ci_ctl` says `the command failed` (the option has no `~`, `$` or quotes of its own: README).
- **Enter no longer shows the URL on the list's last row** (the open run's last row does): `ci/screen.rs` lost its `url` argument, and `tabrail-dash-ci-test-keys` checks Enter opens and Esc comes back with the selection kept.
- **Not done / rejected:** a sliver pane (under 8 columns) can draw a stage row wider than itself, as the list does (clipped by tmux, no wrap); `detail` printing nothing shows what the list gave, unmarked.
- **Public repo:** synthetic names only (`repo-a`, `ci.example`).

## Review Triage Log

Three layers (blind, edge-case, verification-gap) on one diff; every finding has one row. No intent_gap or bad_spec.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| the loop waits 1 s with a press in `t.clicks` (it asked `t.keys` and `t.notes` only): the focus click opens (edge, high) | high | patch | `&& t.clicks.is_empty()` in `ci.rs`, a read in flight is looked at every 200 ms (`turn::pause`) |
| time-based "press that gave the keyboard": a slow turn opens it, a fast double click never opens (edge, blind, gap) | high | patch | `control/focus.rs`, `Click.with_in`: the order of arrival; unit tests of both orders and of the second click |
| `grow-test-more` strip press selects a tab row and cascades; `conn-test-more` press on `ssh host-x` switches tab (gap, high) | high | patch | the CI strip (`xy ci 1 1`), the second conn row (no tab); every press check asserts the dashboard is still the shown window |
| a descendant holding stdout (ssh master) stalls every read to 20 s and leaks a thread and a zombie each 5 s (blind, edge) | medium | patch | `ci/job.rs` answers at exit plus 300 ms, TERMs the group; `job/tests/holder.rs` |
| a failing read of a run that is over repeats every 5 s for ever (edge, blind) | medium | patch | three tries (`Feed.fails`), a test with a script that fails |
| `l` toggling spawns a read per turn (edge) | medium | patch | `view()` leaves the schedule alone |
| the log drifts once capped at 2000 lines while scrolled back (edge, blind) | medium | patch | the log is not replaced while `back > 0`; a unit test |
| the extra read at the end is up to 5 s late when one ran at the time (edge) | low | patch | `settle` leaves `next = 0` when it ended meanwhile |
| keys behind an Enter reach the list; the list's `←`/Esc/`l` ordering in one batch (edge) | low | patch | the `toward` guard also holds on `want`; unit tests in `select/opened.rs` |
| `fit` forces the stage scroll to 0 in the log view (edge, blind) | low | patch | both scrolls clamped in either view |
| times keep counting after the run is gone or over (edge) | low | patch | `Open::clock` (gone) and the running stage counts only while the run does; `screen/tests/clock.rs` |
| a lone trailing `\r` blanks the last log line (edge, blind) | low | patch | trimmed before the split; unit test |
| the clock steps back: reads stop (edge) | low | patch | `due` accepts `next > now + EVERY` |
| stage seconds of any size overflow (blind) | low | patch | clamped to 0..10 million at parse |
| a press is mapped through a fresh `view(now)`: a reorder opens another run (blind) | low | patch | `Select.shown` ids as drawn; unit test |
| the escape check cannot fail on `capture-pane -p` (blind) | medium | patch | `capture-pane -pe`, the red attribute and the link target, plus the pane title |
| "never joined into a shell string" has no test (gap) | medium | patch | a unit test with `; $ \' " & | \`` in the URL and `;touch` as a word |
| cold press into agents and conn reaches the program, not asserted; a tab switch passes (gap) | medium | patch | the agents press shows its tab, every press asserts the shown window, the conn press selects a row |
| stale texts: mouse comment, README row, test header (gap) | medium | patch | rewritten |
| kill in flight on Esc and on hide in the log view, grown rows, Alt+o back (gap) | medium | patch | three steps in `ci-open-test-keys` |
| second and third presses still reach btop (gap) | low | patch | `SecondClick1Pane` and `TripleClick1Pane` leave the system panel out; the grow test reads `list-keys` (the stand-in asks for no mouse) |
| tests: `Instant - 5 s` panics early after boot; sleeps left running (blind) | low | patch | gone with the time window; `checked_sub` in the focus test |
| a row selected by keys opens on its first press (gap, blind) | low | document | README, AGENTS and a unit test pin it |
| `@tabrail_ci_ctl` has no `~`/`$` expansion and a failure has no hint (blind) | low | document | README says so; the exit code is not carried by `Out` |
| a sliver pane: a stage row wider than the pane (edge) | low | reject | the list has the same; clipped, no wrap |
| exit 0 with no output replaces good stages with what the list gave (edge) | low | reject | an empty answer is no stages; the list's fields show |
| grown Esc is the page's, not the run's (gap) | low | document | spec's own Code Map names `grown.rs`; `←` goes back, README and AGENTS say so |
