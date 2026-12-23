---
title: 'The backup panel'
type: 'feature'
created: '2026-12-23'
status: 'done'
baseline_commit: '477c0498fa8cb5b348f250b376c9f47e1d8d3632'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-backup-panel/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-backup-panel/backup-layout.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/stories/10-git-panel.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The state of the backups lives in Grafana boards behind a daily login; Lynn wants it on the dashboard she opens anyway (SPEC CAP-1, GitHub issue #114).

**Approach:** A sixth panel, `tabrail --backup`, the git panel's twin: a command named by `@tabrail_backup` prints lines in a source-agnostic format, the panel lists each backup with its result and an age counting each second, the counts in its title, stale marks, Enter shows a note and a URL; the layout, the focus order, grow, resurrect and the tests know six panels. The default source is story 2 (vmConfig); this story ships the panel and a fake source.

## Boundaries & Constraints

**Always:**
- It is the git panel's twin (`src/git.rs`, `src/git/*`; story 10 of spec-dashboard is its spec, read it): the same option plumbing (`@tabrail_backup` the command, `@tabrail_backup_every` the seconds, default 300, 1..86400 else 300), the same run rules (only while the page is shown, a hidden panel kills a running command with its children, the limit two thirds of the interval, output capped at 4 MiB, one turn a second so ages count), the same stale mark (`stale 2m` while the last run failed or no good answer came for twice the interval, rows kept), the selection that follows its row by id, Enter's text on the last row until the next move, `+N more`, a click selects and nothing grows, the grown panel scrolls every row with the back mark and Esc. Reuse `ci::job`, `ci::screen::last`, `age.rs`, `shown.rs`, `grown.rs`, `input/keys.rs`; share the parser with git only where it saves lines, and change nothing the git or CI panel does.
- **Line format** (`backup-layout.md`): tab-separated, at least six fields, extra ignored, control characters stripped, a repeated id dropped, bad lines skipped; lines but none valid is a failure, empty output a valid empty answer: `kind id name ref state since [url [note]]`. `backup`: state `failed`, `late`, `running` or `ok` (any other skips the line), `since` the epoch of the last run's end (a running one's start), a `since` that is no number skips the line. `stat`: name a label, ref a value, shown in the title as `1 failed · 2 ok` in the source's order. Any other kind is skipped. The panel never judges an age: `late` is the source's.
- **Order:** `failed`, `late`, `running`, `ok`, each oldest first. Marks and colours are the build's choice (red for `failed`, a different mark for `late` and `running`, the rest dim).
- **Layout:** the top row stays agents, CI, git; the bottom row becomes connections, backup, system. `size` in `tabrail-dash-build` gives btop what is left after connections (24 at least) and backup (30, 24 at least); a page too narrow for it keeps btop's own too-small line (a window under about 165 columns), and no row of the top changes. A dashboard open with five panels keeps its five; a layout restored from resurrect restores what was saved; a killed panel is not rebuilt. `@dash_big` gains a sixth field, backup's width (a value of five fields has the default for it), and `dflt`, `shrink`, `grow` and `fill` know the third bottom panel: `resize-pane -x` on a pane as wide as its whole split climbs to the sidebar's (AGENTS.md): verify with `window_layout` that the sidebar, the reader bar and `@sidebar_width` never change. Focus order (`PANELS`, Alt+e, the menu's `n`): agents, CI, git, connections, backup, system; `←` and `→` in the bottom row go to the neighbour, `↑` and `↓` as story 7's rule.
- The panel is told it holds the keyboard (`TOLD`, `[backup]=1`), is never `@sidebar`, and no `sleep` is named as the binary; an old binary older than its source runs the stand-in (`prog` in `tabrail-dash`, `tabrail-dash-panel`).
- The repo is public: synthetic names only (`backup-a`, `backup-b`, `boards.example`). Nothing in a build or test contacts a backup host, a metrics backend or Grafana; the fake source only.
- README, AGENTS.md (`@tabrail_backup`, `@tabrail_backup_every`, `@dash_panel` value `backup`), CHANGELOG line and a `Check:` bullet.

**Never:** a backup action from the page (start, restart, delete, verify); a second tmux control client; backup rows in `@tabrail_ci`'s or `@tabrail_git`'s output; a change to the CI or git panel's behaviour; a file over 100 lines (`src/main.rs` is exactly 100: a `mod backup;` and a `Mode::Backup` branch need room made elsewhere).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Rows | fake prints `failed`, `running`, `ok`, `late` backups and two `stat` | rows in the order above, counts in the title, ages counting | N/A |
| Failing source | fake exits 1 / hangs | rows stay with `stale` and an age, the other five panels keep updating, the hung command killed at the limit | N/A |
| No option | `@tabrail_backup` unset | one line saying how to set it, no command | N/A |
| Enter | on a row | its note, then its URL, on the last row until the next move | N/A |
| Hidden | page hidden | no command runs, a running one is killed | N/A |
| Open page | a five-panel dashboard open before the upgrade | stays five; closed and reopened it has six | N/A |
| Focus | Alt+e six times; `→` in connections | agents, CI, git, connections, backup, system, agents; `→` goes to backup | N/A |
| Grown | grow key in backup, then back | whole page, `j` scrolls every row; `window_layout` back to the cell | N/A |
| Narrow | 160 columns | btop prints its own too-small line, connections 24 and backup 30 columns, nothing else moves | N/A |
| Bad lines | wrong state, no number, one field short, repeated id | skipped, the rest shown | all bad: stale, not an empty list |

</frozen-after-approval>

## Code Map

- The template: `src/git.rs` (89), `src/git/parse.rs` (46), `rows.rs` (89), `screen.rs` (80), `select.rs` (74), `source.rs` (93: reads `#{@tabrail_git_every}|#{@tabrail_git}` through the hub), tests under `src/git/*/tests.rs`; `src/main.rs` (100: `mod git;` :18, `Mode::Git` :54, the comment :51), `src/args.rs` (`--git` :7, :34) and `src/args/tests.rs` :12, :21.
- Every place that names the panels (found with `git grep -n -E 'agents ci git conn|git conn|conn system|"git"|--git|\[git\]|PANELS'`, 2026-12-23): `tabrail-dash` :4 (comment), :22 `PANELS`, :30 `prog`, :38 `TOLD`, :70-76 (the focus loop); `tabrail-dash-build` :2-4 and `build` :19-27 (agents' pane, `conn` a vertical split of it, `sys` a horizontal split of `conn`, `ci` and `git` splits of the top: backup is a horizontal split off `conn`, between it and `sys`); `tabrail-dash-grow` :5 (`@dash_big`'s fields), :20 (`dflt`), :26-27 (`row` and `rest`: the bottom row has three), :35-48 (`shrink`), :61-65 (`@dash_big` written); `tabrail-dash-keep`, `tabrail-dash.tmux`, `tabrail-dash-panel`, `tabrail-mouse.tmux` (the press rule names the panels), `src/grown.rs:1`, `src/input/go.rs:1`, `src/input/keys.rs:1` (comments); README (every list of the five panels, the options, the layout), AGENTS.md (the options and `@dash_panel` values), `test/tabrail-perf-test` (`DASH=1` counts panels).
- Tests that assert five panels or the focus order (update, never weaken; `git grep -n -E 'conn system|git conn|== 5' test/` finds the rest): `tabrail-dash-test:36` (`wc -l == 5`), `tabrail-dash-test-edge:22-24` (five; `@dash_told` count), `tabrail-dash-test-keys:8` (`ci git conn system agents ci`), `tabrail-dash-test-restore`, `tabrail-dash-system-test-edge:31-32,39-40` (five; widths: btop's and connections'), `tabrail-dash-arrows-test`, `tabrail-dash-grow-test` (`to()` allows a number of presses: too few), `-grow-test-more`, `tabrail-dash-conn-test`, `tabrail-dash-ci-test-keys`, `tabrail-dash-agents-test-keys`.
- Template for the fake and the test: `test/tabrail-dash-git-fake` (`kind|id|name|ref|state|SECONDS AGO|url|note` lines in `DIR/rows`, `hang`, `fail`, `partial` by files), `tabrail-dash-git-test` and `-keys` (32 checks).

## Tasks & Acceptance

**Execution:**
- [x] `src/backup.rs` + `src/backup/*` (parse, rows, screen, select, source; share with git where it saves lines), `src/main.rs` and `src/args.rs` mode `--backup`.
- [x] the bash layout and every place in the Code Map list; the stand-in in `tabrail-dash-panel`.
- [x] `test/tabrail-dash-backup-fake`, `test/tabrail-dash-backup-test` (+ `-keys`), the updated tests, `tabrail-perf-test` with the page hidden at six panels, `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given the fake source with a failed, a late, a running and an ok backup and two counts, then the panel shows four rows in that order, the counts in its title and ages counting each second; a failing or hanging source leaves its rows stale while the other panels update.
- Given the keyboard, then Alt+e and the arrows walk agents, CI, git, connections, backup, system; Enter shows the note and URL; the grown panel scrolls every row and the layout comes back to the cell.
- Given a hidden page, then nothing runs and a running command is killed.
- Given a dashboard open with five panels, then it stays five; a new one has six; resurrect restores what was saved.
- Given a 231-column window, then the six panels are laid out and `window_layout` of the sidebar, the reader bar and the other tabs is unchanged; at 160 columns only btop gives way.
- Given the perf test at 75 tabs with the page hidden, then the figures are no worse than main's.

## Verification

**Commands:**
- `cargo test`; every `test/tabrail-dash-*` test, `tabrail-perf-test 5 75`, `tabrail-reader-test`, `tabrail-bar-test`, `tabrail-restore-test`, one at a time -- expected: no FAIL.

## Implementation Notes

- **The change:** `src/backup.rs` and `src/backup/{parse,rows,source,screen,select}.rs` (the git panel's files, each a copy with its own names: one kind `backup`, the states `failed`, `late`, `running`, `ok`, the options `@tabrail_backup` and `@tabrail_backup_every` (300), Enter's note then URL), `--backup` in `src/args.rs` and `src/main.rs` (its header comment rewrapped from six lines to four: the file is at 100 lines again with `mod backup;` and the new mode), `tabrail-dash` (`PANELS`, `prog`, `TOLD`), `tabrail-dash-build` (the split off connections, `widths`, `size`), `tabrail-dash-grow` (`dflt`, `fill`, `shrink`, `grow`: `@dash_big` has a sixth field), comments in `tabrail-dash-panel`, `tabrail-dash.tmux`, `src/grown.rs`, `src/input/{go,keys}.rs`. The shell tests: `tabrail-dash-backup-fake`, `tabrail-dash-backup-test` and `-keys`; the existing ones updated.
- **The page, measured on throwaway servers (window width: connections / backup / btop):** 231: 60 / 30 / 112; 200: 45 / 30 / 96; 180: 36 / 30 / 85; 166: 26 / 30 / 81; 164: 25 / 30 / 80; 160: 24 / 30 / 77; 136: 24 / 30 / 53; 100: 24 / 30 / 17; 70: 24 / 8 / 9. tmux scales the three panes when the sidebar joins and gave btop one column more than asked, so connections came out at 23 below 160: `size` leaves that column out where connections has just its 24. A window of 164 columns or more has btop's 80.
- **Where the frozen text was read one way:** "btop what is left after connections (24 at least) and backup" is the existing rule (55% of the page, 80 columns) with backup's 30 taken from connections ("24 at least" makes connections a floor, so btop keeps its 55% share at wide windows), not btop taking everything but 54 columns, which would give btop 148 of 231 (arithmetic, not built). Connections therefore has 24 (not about 50) in a window of 160 and 60 (not 77) in one of 231; `tabrail-dash-conn-test` runs in a 231-column window, `tabrail-dash-system-test` in 200, so that their rows and btop's 80 are what they were.
- **The row of a 30-column panel:** the mark, the name, the state and the age, nothing cut but the text (the git panel's row, name second, gave a name of three characters): `✗ backup-a  failed   5h`; what a backup covers and its note follow where the panel has twelve columns more (grown, a wide window). The empty-list lines are one line of 29 columns (`set @tabrail_backup (README)`). Enter's note and URL are cut at 29 columns in the small panel and whole when grown, as the spec's example line is.
- **Beyond the git twin:** while no `@tabrail_backup` is set the options are read every 5 s (the git panel's 120 s), so a command set on an open page starts within seconds; a line that is no row does not take its id; a fraction in an epoch is dropped; an empty name shows the id; the scaled widths of a grown bottom row that would leave connections under its 24 give way to the defaults.
- **Limits:** a source that prints nothing and exits 0 is an answer of no backups (the rows go): a source must fail with a non-zero exit (README); a `since` of 0 reads as days since 1970; the states are the four, any other skips the line (spec); Enter's text stays until the next move though a refresh changes the row (as the git panel's); an `@tabrail_backup` with a newline reads as its first line; the five-panel fallback sizes (`widths` with no backup pane) and the narrow-page branches have the sweep of window widths and no more.
- **Verification:** `cargo test` 492 + 7; every one of the 55 `test/*-test`, one at a time, on 588bc75 with the release tip merged and her groups hash `d42e44bd9c47` unchanged around each: rc 0, no FAIL (the dashboard tests: `dash-backup` 40, `dash-test` 35, `dash-grow` 76, `dash-conn` 65, `dash-arrows` 34, `dash-system` 27, `dash-git` 32, `dash-agents` 29, `dash-ci` 32, `reader` 34, `bar` 26, `restore` 11). `DASH=1 tabrail-perf-test 5 75` (the dashboard open, its page hidden), head, base (the release tip), base, head: switch 31 and 29 ms against 31 and 33, max 41 and 41 against 57 and 49, idle 0.77 and 0.73% against 0.72 and 0.80%, a hook call 11.6 and 11.3 ms against 13.0 and 12.3, PSS 53.6 and 53.7 MiB against 53.9 and 54.0; the hidden backup panel is 0.2 MiB. Not run: a real source, the layout in the real window (the default may be vetoed: a sixth panel, backup 30 columns, btop giving way under about 164).

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap) on the diff without `_bmad-output`, one round, before the last runs.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a line that is no row took its id: a later valid line of it was dropped (blind, edge: medium) | medium | patch | the id is taken only by a row or a count; unit test |
| a command set on an open page with `@tabrail_backup` unset starts only after the interval (300 s), the Check promised seconds (blind: medium) | medium | patch | the options are read every 5 s while none is named (`source::wait`); unit test; README |
| the grown bottom row scaled to a smaller window left connections 1 to 18 columns or backup 20 (edge, gap: medium) | medium | patch | scaled widths that leave connections under 24 give way to the defaults; the resize checks of grow-test-more and -edge assert them, and a wider resize asserts backup's scaled width |
| a failing command's partial rows were not pinned (gap: medium) | medium | patch | unit test `a_failing_command_that_printed_rows_updates_and_adds_them_and_keeps_the_others` |
| a press in the grown panel or a scrolled list was only a unit of `Select` (gap: medium) | medium | patch | a unit test with `top > 0` and a back mark; a click on the grown panel in the keys test |
| the bottom row's rounding and fallbacks pinned at five widths (blind, gap: medium) | medium | patch | a sweep of eleven window widths (80 to 231): the three widths and two borders are the page, connections 24 or more, backup 24 to 30, btop 80 or more from 164 |
| a bottom row of two (connections or system closed) had no test (gap: medium) | medium | patch | grown and back exactly: backup and system, connections and backup |
| the CHANGELOG Check said five presses to backup (blind, edge: medium) | medium | patch | four from agents |
| the text of a 30-column row cut to four characters beside a short name (edge: low) | low | patch | the text needs twelve columns |
| fractional epochs (`date +%s.%N`) skipped the row (edge: low) | low | patch | the fraction is dropped; unit test |
| a note with blanks, an empty name (blind, edge: low) | low | patch | the note is trimmed, an empty name is the id |
| the empty-state lines did not fit 29 columns (own, by the first run) | low | patch | `set @tabrail_backup (README)`, `waiting for the source`; unit test at 30 columns |
| connections' rows at 24 columns read by no test, and the conn and system tests moved to wide windows (gap: medium) | medium | document | the panel's own checks at 6 columns (arrows test) and its unit tests at width 24 stand; the two tests keep what they asserted in a window where connections has its old width; README and CHANGELOG say connections has 24 at the default window |
| the backup panel outranks btop's 80 until a page of 56 columns: at 160 the default window loses btop (blind: medium) | medium | document | the frozen Layout text; README, CHANGELOG and the notes say it plainly |
| `stat` lines need all six fields (blind: low) | low | document | README (the layout file already says it) |
| empty output with exit 0 wipes the rows (blind: low) | low | document | the spec's rule; README tells source authors to exit non-zero |
| Enter's URL is cut in the 30-column panel, no key opens or copies it (blind, edge: low) | low | document | the spec's note-then-URL line; whole when grown; README |
| a state outside the four skips the line (edge: low) | low | reject | the frozen text |
| a `since` in the future or in milliseconds shows `0s` (edge: low) | low | document | README: seconds; the source's duty |
| Enter's text and an option with a newline are as the git panel's (edge: low) | low | reject | twin behaviour, changed in none of the three |
| the CI, git and backup panels are three copies (blind, edge: low) | low | document | AGENTS.md says a fix to one belongs in the other two |
| the five-panel fallback sizes and the 78 to 83 column branch without a direct test (gap: low) | low | defer | the sweep covers 80, 90 and 100; the fallback is reachable only from a restored grown layout of a dashboard older than the panel |
| `tabrail-dash-ci-open-test` pressed no backup panel; the Alt+e check of the five-panel page accepted two rotations (gap: low) | low | patch | backup in the loop; the check names the five panels visited |
