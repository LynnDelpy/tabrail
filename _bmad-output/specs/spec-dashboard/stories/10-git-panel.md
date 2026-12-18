---
title: 'The git panel'
type: 'feature'
created: '2026-12-18'
status: 'done'
baseline_commit: '7200c36136d21e764ebb465bd82291fdae6fc0ff'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Open pull requests and unfinished local work are spread over GitHub and ~75 tabs; Lynn wants them on the dashboard with a few counts (SPEC CAP-10).

**Approach:** A fifth panel, `tabrail --git`, next to the CI panel: a command named by `@tabrail_git` prints lines in a source-agnostic format, the panel lists them (pull requests first, then local repos), the counts in its title, stale marks, Enter shows a URL or a path, and the layout, the focus order, grow, resurrect and the tests know five panels. The default source is story 11 (vmConfig); this story ships the panel and a fake source.

## Boundaries & Constraints

**Always:**
- It is the CI panel's twin, as stories 12 and 13 leave it (clicks select, no click grows, the same keys and the same message row where they apply: `r`/`c`/open do not apply to git rows): the same option plumbing (`@tabrail_git` the command, `@tabrail_git_every` the seconds, default 120, 1..86400 else 120), the same run rules (a command runs only while the page is shown, a hidden panel kills a running one with its children, the time limit is two thirds of the interval, output capped at 4 MiB, one turn a second so ages count), the same stale mark (`stale 2m` while the last run failed or no good answer came for 2x the interval, rows kept), the same selection that follows its row by id, Enter's text on the last row until the next move, `+N more`, and the grown panel scrolls every row with the back mark and Esc. Reuse `ci/job.rs`, `age.rs`, `shown.rs`, `grown.rs`, `input/keys.rs`, `control::Tmux`, `draw::{fg,fit,changes}`; `ci/source.rs` has the option names (:63), parser (:49) and `Table` (:51) hard-wired and `ci/select.rs` is typed to `Run`: parameterise or copy-adapt, files stay under 100 lines.
- **Line format** (tab-separated, at least 6 fields, extra ignored, control characters stripped, a repeated id dropped, bad lines skipped; lines but none valid is a failure, empty output a valid empty answer): `kind, id, name, ref, state, since[, url[, note]]`.
  - `pr`: name the repo, ref `#412 title`, state `review` (waits for her review), `failing`, `changes` (changes requested of hers), `approved`, `pending`, `open` or `draft`; since the creation epoch; url; note empty.
  - `repo`: name the directory's name, ref the branch, state `dirty`, `ahead`, `behind` or `diverged`; since the last commit's epoch; url the path (shown as a path); note `3 changed, 2 ahead`.
  - `stat`: name a label, ref a value (`PRs`, `3`): the title shows them as `3 PRs · 1 to review · 2 dirty`, in the source's order. Any other kind is skipped.
- **Order:** `pr` rows first: `review`, `failing`, `changes`, `approved`, `pending`, `open`, `draft`, each oldest first; then `repo` rows: `dirty`, `ahead`, `behind`, `diverged`, oldest first. Marks and colours are the build's choice (red for `failing`, a lit mark for `review`).
- **Layout:** the top row is agents, CI, git (git split off the CI pane), the bottom row connections, system, as `dashboard-layout.md` shows; focus order (`PANELS`, Alt+e, the menu's `n`) agents, CI, git, connections, system. A dashboard already open with four panels keeps its four (README:149's precedent); a layout restored from resurrect restores what was saved; a killed panel is not rebuilt (as before). `@dash_big` gains a git-width field with the old four-field value falling back to defaults (`tabrail-dash-grow:42`), `dflt`, `shrink`, `grow` and `fill` know it (`mate` becomes a set; the trap in AGENTS.md: `resize-pane -x` on a pane as wide as its whole split climbs to the sidebar's: verify with `window_layout` that the sidebar, the reader bar and `@sidebar_width` never change). The panel is told it holds the keyboard (`TOLD`, `[git]=1`) and is never `@sidebar`; no child is named as the binary; one control client.
- At least 40 columns per top panel at a 160-column window (page 133), sensible text cut at any width; the 70-, 136- and 200-column checks of `tabrail-dash-system-test-edge:35-40` hold.
- The arrows of story 7 and the focus order of Alt+e work with five panels; a press into the panel gives it the keyboard and nothing grows (story 12 took the click-to-grow away: the mouse rule in `tabrail-mouse.tmux` is already one for every panel); a click on a row selects it, Enter shows the URL or path as before, and the second-click drill-in is not built for git rows (a pull request's detail is a later story).
- The repo is public: synthetic names only in fixtures, README, CHANGELOG, PR text. Nothing in a build or test contacts GitHub or runs a real `gh` or `git` against a real repo of hers; the fake source only.
- README, AGENTS.md (`@tabrail_git`, `@tabrail_git_every`, `@dash_panel` value `git`), CHANGELOG.md line and a `Check:` bullet.

**Never:** a git action from the page (merge, review, push, pull, fetch, checkout); a second tmux control client; the git rows in `@tabrail_ci`'s output; a panel killed with the hub; a change to the CI panel's behaviour.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Rows | fake prints 3 `pr`, 2 `repo`, 2 `stat` | 5 rows in the order above, counts in the title, ages counting | N/A |
| Failing source | fake exits 1 / hangs | rows stay with `stale` and an age, the agents and CI panels keep updating, the hung command killed at the limit | N/A |
| No option | `@tabrail_git` unset | one line saying how to set it, no command | N/A |
| Enter | on a `pr` / on a `repo` | its URL / its path on the last row until the next move | N/A |
| Hidden | page hidden | no command runs, a running one is killed | N/A |
| Open page | a four-panel dashboard open before the upgrade | stays four; closed and reopened it has five | N/A |
| Focus | Alt+e five times; `→` in CI | agents, CI, git, connections, system, agents; `→` goes to git | N/A |
| Grown | grow key in git, then back | whole page, `j` scrolls every row; `window_layout` back to the cell | N/A |
| Narrow | 160 columns | three top panels of at least 40 columns | N/A |

</frozen-after-approval>

## Code Map

- `src/ci.rs` (89: `run` :36-54, turn loop :57-88, hide/refresh), `ci/source.rs` (88: `Source::hide` :25-28, `refresh` :31-43, `start` :62-74 reads `#{@tabrail_ci_every}|#{@tabrail_ci}` through the hub :63, stale :76-84), `ci/job.rs` (82), `ci/parse.rs` (:1-2 format, :15-18, :24-27 none-valid is failure), `ci/runs.rs` (State, Run, 15-minute KEEP, order :70-79: CI-specific), `ci/screen.rs` (96: body, `+N more`, last row, stale), `ci/select.rs` (52: selection by id, Enter URL :29, cleared :34-46), `grown.rs`, `shown.rs` (97), `age.rs`. `main.rs` (96): modes `--agents` :47, `--ci` :50, `--conn` :53, `mod ci;` :8; a `mod git;` and a branch make exactly 100: shorten elsewhere. `tabrail-dash` `prog` :24-32 (a binary older than its source runs `tabrail-dash-panel NAME`: add the name there, `tabrail-dash-panel:1-30`).
- Every place that names the panels, so none is forgotten: `tabrail-dash` :3-4,8,15,21 (`PANELS`),24-32,36 (`TOLD`),53,81; `tabrail-dash-build` :2-8,20-26 (conn is a vertical split of the agents pane :23, sys a horizontal split of conn :24, ci a horizontal split of agents `-l 55%` :25; `size` :9-18), `tabrail-dash-grow` :6-8,17-21,25-31,43-45,60-61 (`@dash_big` = `PWxPH CW SH SW` :61, read :40), `tabrail-dash-keep` :13,29-30, `tabrail-dash.tmux` :6,37, `tabrail-mouse.tmux:37`, `tabrail-dash-panel:2`, `main.rs`, `src/grown.rs:1`, `src/input/keys.rs:1`, `test/tabrail-perf-test:10,96`, README :132-135,161-175,203-206,218,443-444,510-512,540, AGENTS.md :49,55, `dashboard-layout.md`.
- Tests that assert four panels or the focus order (update, never weaken): `tabrail-dash-test:35-36,41` (`wc -l == 4`; conn+system width == agents+ci width breaks with a third top panel), `-test-edge:15,22-24` (four panels, `@dash_told` count 3 becomes 4), `-test-restore:22-23` (`"agents ci conn system "`), `tabrail-dash-system-test-edge:31-32,39-40`, `-test-keys:8,18`, `tabrail-dash-ci-test-keys:21-24`, `tabrail-dash-agents-test-keys:22-23`, `-grow-test-more:53-54`, `-grow-test:29` (`to()` allows 3 presses: too few) and `tabrail-dash-conn-test:24` (4).
- Template for the fake: `test/tabrail-dash-ci-fake` (16 lines: `DIR/runs`, a log, `hang`, `fail`, `partial` by files), `tabrail-dash-ci-test` (96 lines: a git test needs its own file and keys file).

## Tasks & Acceptance

**Execution:**
- [x] `src/git.rs` + `src/git/*` (parse, rows, screen, select; a shared source/job where it saves lines), `main.rs` mode `--git`.
- [x] the bash layout and every place in the Code Map list; the stand-in in `tabrail-dash-panel`.
- [x] `test/tabrail-dash-git-fake`, `test/tabrail-dash-git-test` (+ `-keys`), the updated tests, `tabrail-perf-test` at five panels, `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given the fake source with 3 pull requests, 2 repos and 2 counts, then the panel shows 5 rows in order, the counts in its title and ages counting each second; a failing or hanging source leaves its rows stale while the other panels update.
- Given the keyboard, then Alt+e and the arrows walk agents, CI, git, connections, system; Enter shows the URL or the path; the grown panel scrolls every row and the layout comes back to the cell.
- Given a hidden page, then nothing runs and a running command is killed.
- Given a dashboard open with four panels, then it stays four; a new one has five; resurrect restores what was saved.
- Given the perf test at 75 tabs, then the figures are no worse than main's.

## Verification

**Commands:**
- `cargo test`; every `test/tabrail-dash-*` test, `tabrail-perf-test 5 75`, `tabrail-reader-test`, `tabrail-bar-test`, `tabrail-restore-test`, one at a time -- expected: no FAIL.

## Implementation Notes

- **Process:** built in the order panel (Rust, unit tests) then layout (bash) then the tests that name panels, then the git tests; three read-only reviewers (blind, edge-case, verification-gap) on the diff; every dashboard test ran one at a time with the groups file's hash around it (unchanged each time).
- **The panel:** `src/git.rs` + `src/git/{parse,rows,source,screen,select}.rs`, the CI panel's twin without the open run: `ci::job` (the command under `timeout`, its pipe read by a thread) and `ci::screen::last` (the last row's `stale 2m`, `+N more`) are `pub(crate)` and shared, nothing else of CI changed. Lines `kind id name ref state since [url [note]]`; `pr`, `repo`, `stat`, any other kind skipped; ids unique within a kind; control characters stripped; a bad state (per kind) or a bad `since` skips the line. Title `git  3 PRs · 1 dirty` (`value label`, the source's order). Rows by state (the enum's order: review, failing, changes, approved, pending, open, draft, dirty, ahead, behind, diverged), then oldest first. Enter shows the URL or path on the last row until the next move; a press selects, a second press does nothing, `r`, `c` and `l` do nothing (asserted).
- **Layout:** `PANELS=(agents ci git conn system)`; `tabrail-dash-build` makes CI 67% of agents' pane's width then splits git off CI at 50%: thirds (43/44/44 at 133 columns, 40 or more at 160 columns of window, asserted). `dflt` gives CI a third where there is a git pane and 55% where there is none (a dashboard made before keeps its four). `@dash_big` has a fifth field, git's width (a value of four fields has the default for it). `shrink` restores three on top by resizing agents then CI (git takes the rest), two with git by resizing git, two without by resizing CI as before; a size that falls back (a layout restored grown) takes both top defaults.
- **Tests:** every test that asserted four panels, the focus order or a width equation was changed to five and the equation of three, none weakened (the reviewers' list of assertions that lost something: the CI panel's `↑` edge and the grow-test-more partial row, both restored or widened). New: `tabrail-dash-git-test` (+ `-keys`, `-fake`, 32 checks; no `gh`, no `git`, no GitHub).
- **Perf (`tabrail-perf-test 5 75`, this machine, one run each on this branch, nothing else running; the peer's ABBA is the comparison):** plain, 5 tabs: switch 9 ms (max 13), reader 22 ms, idle 0.08%; 75 tabs: switch 29 ms (max 35), reader 38 ms, idle 0.67%, pss 52.5 MiB. `DASH=1` (five panels, the page hidden), 5 tabs: switch 9 ms (max 24), idle 0.13%; 75 tabs: switch 30 ms (max 39), reader 40 ms, idle 0.70%, pss 53.7 MiB, agents 0.4, CI 0.2, git 0.2, connections 0.3 MiB. Earlier runs of the release tip without the git panel: 75 tabs switch 28 to 40 ms, idle 0.67 to 0.72%.
- **Public repo:** `repo-a`, `repo-b`, `#412 add retry`, `/home/test/docs`, `ci.example` only.
- **Not done / limits:** a source's `since` in the future shows `0s`; widths count characters, not terminal cells (as the CI panel's and `draw::fit`): a wide emoji in a title can push the age one cell off the row, which tmux then drops; a panel killed by hand is not rebuilt (as before).

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `shrink` restored nothing for a top row of agents and git, or CI and git (blind, edge, gap: high) | high | patch | `elif git and (ci or agents)`: git gets its width; a grow and give-back of each, layout exact (`grow-test-more`, `-edge`) |
| a layout restored grown (CI 1 wide, git wide) could not be repaired: the `aw` clamp hid it (edge) | medium | patch | a size that falls back takes both defaults (CI and git); a check with `1 .. $((PW - 4))` |
| `read`'s last variable took extra fields: an arithmetic error aborted `shrink` before `set -pu` (edge) | low | patch | `read -r w0 h0 cw sh sw gw _` |
| the hidden-page check could not fail: the hung command was already gone (gap: high; blind) | high | patch | `touch hang`, wait for the process, then hide; `[[ -n $sl ]]` guards on both kill checks |
| `prog git`'s old-binary guard was asserted nowhere (gap) | medium | patch | `touch src/git.rs` in the old tree; one placeholder for git |
| a grown git panel was not compared with the reader bar, `@sidebar_width`, zoom and the other tabs (gap) | medium | patch | the CI block's checks for git in `grow-test` |
| git's share of the way back was never measured (gap) | medium | patch | git's width scaled after a resize while grown; the fallback check for git |
| a pull request and a repo with the same id lost one row (blind: low) | low | patch | rows keyed by kind and id; unit test |
| only five states were ordered, no mark or colour was asserted (gap) | medium | patch | one test with all eleven, one for the eleven marks and the colours of failing, review and pending |
| the empty-state line was not cut to the pane (gap) | medium | patch | `fit`; a test at widths 8, 20 and 40 |
| the git test lacked the CI twin's option checks, and its `shown again` was looser (gap) | medium | patch | another failing `@tabrail_git`, unset while shown, `n + 1` within 2 s; `every 0` is `source::every_of`'s unit test |
| the ages check passed on a refresh-only redraw, the other claimed what it did not compare (gap) | medium | patch | three samples a second apart; the hang check compares the age |
| the arrows test lost CI's `↑` edge, `marks()` skipped git, `↓` from git was untested (gap) | medium | patch | the edge back, git in `marks()`, `↓` from git goes to system |
| a second press and `r`, `c`, `l` on a git row (gap) | low | patch | a unit test |
| "j there moves nothing" sent no `j` (blind) | low | patch | `key j` |
| `now - since` could overflow `i64` (edge) | low | patch | `saturating_sub` |
| a login's home path in a parse test of a public repo (gap) | low | patch | `/home/test/repo-b`; a scrub over the added lines |
| lists naming the panels without git (comments, README, CHANGELOG, two test loops) (gap) | low | patch | updated; `dashboard-layout.md`'s older sections are the frozen spec's |
| widths count characters, not cells (blind, edge) | low | document | shared with the CI panel and `draw::fit`; here in the notes |
| a four-panel dashboard is simulated by killing git (gap) | low | document | no code path makes a panel but `tabrail-dash-build`; `dash-test` asserts five after each open |
| resize while grown for a pair with git, the CI panel's updating next to a stale git (gap) | low | reject | the same `regrow` and `fill` as for three; the git test has no CI source, and the panels are processes of their own |
| no automated assertion for "perf no worse than main" (gap) | low | document | the figures in the PR, the peer's ABBA |

