---
title: 'The backup panel'
type: 'feature'
created: '2026-12-23'
status: 'in-progress'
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
- [ ] `src/backup.rs` + `src/backup/*` (parse, rows, screen, select, source; share with git where it saves lines), `src/main.rs` and `src/args.rs` mode `--backup`.
- [ ] the bash layout and every place in the Code Map list; the stand-in in `tabrail-dash-panel`.
- [ ] `test/tabrail-dash-backup-fake`, `test/tabrail-dash-backup-test` (+ `-keys`), the updated tests, `tabrail-perf-test` with the page hidden at six panels, `README.md`, `AGENTS.md`, `CHANGELOG.md`.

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
