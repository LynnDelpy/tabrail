---
title: 'The keys page'
type: 'feature'
created: '2026-12-26'
status: 'done'
baseline_commit: 'dc5455ebae427d5c84f76171eb0a6ca0fa68d1cf'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-tabrail-menu/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** tabrail's keys are spread over five tmux files, the dashboard's own readers and the menu; none lists them, so a key can be added and never found (SPEC CAP-3).

**Approach:** one file, `tabrail-keys.list` (group, key, what it does, and where it lives: `tmux` for a binding, `pane` for a key a panel's program reads, `menu` for a menu letter), read by `tabrail-keys-page` (a popup in the style of `tabrail-name`, grouped, scrollable with the wheel and j/k, `q` leaves) and by the menu's `?` entry (story 1) and a key. The README's key table is generated from the same file or checked against it. A test builds a throwaway server from the sourced tmux files and compares: every `tmux` row has a binding in `list-keys` and every tabrail binding in `list-keys` has a row; `pane` rows are not looked up (a program reads them), `menu` rows against `tabrail-menu`'s letters.

## Boundaries & Constraints

**Always:**
- The file is the only list; a key added without a row fails the test, a row without a key too.
- The page draws without the sidebar and without a tmux call per redraw; wide characters measured as `width.rs` does.
- Files under 100 lines; `test/tabrail-keys-test` on a throwaway server, one test at a time, her groups hash around each; README, AGENTS.md (the file, the rule that a new key gets a row), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** read her real tmux config; list a key that is hers (lazygit's), only tabrail's.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Page | `?` in the menu | a popup with every group and its keys | N/A |
| Drift, binding | a `bind` with no row | the test fails and names it | N/A |
| Drift, row | a row with no binding | the test fails and names it | N/A |
| Pane keys | the dashboard's arrows | listed, not looked up | N/A |
| Menu letters | a letter not in the menu | the test fails | N/A |
| Small pane | a popup of 10 rows | scrolls, nothing wraps | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-keys.tmux`, `tabrail-mouse.tmux`, `tabrail-panes.tmux`, `tabrail-dash.tmux`, `tabrail.tmux`, `src/input/keys.rs`, story 1's `tabrail-menu`, `tabrail-name`, `tabrail-move`, `src/width.rs`.
- Tests: `test/tabrail-keys-test`.

## Tasks & Acceptance

**Execution:**
- [x] The list file, the page, the `?` entry and a key, the drift test, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row, then the test's verdict and the page's text.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-keys-test`, `test/tabrail-menu-test`, `cargo test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `tabrail-keys.list` (new, 75 lines: five header comments and 70 rows), `tabrail-keys-page` (new, 21 lines: the popup launcher, `--md` and `--readme`), `src/keypage.rs` (95), `src/keypage/lines.rs` (43), `src/keypage/tests.rs` (91: 6 unit tests), `src/args.rs` (+`Mode::Keys`, `--keys FILE`), `src/main.rs` (a `mod`, one arm: one of its comment blocks is reflowed by two lines so the three Ci/Conn/Git arms stay as they were: still 100 lines), `src/settings.rs` (`size()` is `pub(crate)`), `tabrail-keys.tmux` and `tabrail-panes.tmux` (a `?` each), `tabrail-menu-items` (the `keys page` entry between `i` and `u`), `test/tabrail-keys-test` (+ `-more`), `test/tabrail-menu-test` (two story-1 pins, below), README (`## Keys` with the generated table, bullets, two Files rows), AGENTS.md, CHANGELOG. `tabrail.tmux` unchanged.

Readings (the spec chat's yes, 2026-12-27, with its changes):
- The page is a Rust mode, `tabrail --keys FILE`, opened by a bash launcher in a popup as `tabrail-settings` opens the settings page; it reads the keys with `input::keys` (the wheel and `j k` are `Up`/`Down`, the arrows their own), asks the terminal's size with the settings page's `stty size` and calls no tmux; one frame is one write; Esc, `q` and input that ends (a client that went) all put the alternate screen, the mouse reporting, the cursor and `stty` back.
- **The frozen sentence "wide characters measured as `width.rs` does" has a wrong premise**: `src/width.rs` is the sidebar's column width, there is no character-width code in the repo (the sidebar, the panels and the settings page count `chars().count()` and a wide character spills). The intent, nothing wraps, is met by cutting every line at the width and by a check that the list holds no wide character (the spec chat: noted as a wrong premise, no table, no new module).
- The list: one row per line, five fields with a TAB (the first lines say so, and the test names a line of spaces); `tmux` rows carry `TABLE:KEY` of `list-keys` (several, comma-separated, for a row that stands for more), `menu` rows the menu's letter, `pane` rows `-` (a program reads those keys: the test cannot look them up, and says so in the header and README). 70 rows, 11 groups; the prefix keys (`M t & Space`) are in a group that says they need a prefix.
- What a "tabrail binding" is: the keyboard bindings of `list-keys` on a server that sourced `tabrail.tmux` that a `-f /dev/null` server does not have in that form (new or changed): 44. Mouse bindings (155 on tmux 3.8) are left out by the key's name (`Mouse`, `Wheel`, `DoubleClick`, `TripleClick`, `SecondClick`, with `S-`, `M-`, `C-`) and each must fit tmux's mouse-key grammar, so an exclusion that took a keyboard binding fails; the number is pinned (`== 155`), so a change in `tabrail-mouse*.tmux` shows in the diff. The test's own `C-Space` binding of the menu is not tabrail's and is left out by name.
- No root key opens the page (every Alt letter is taken): the menu's `?` (a `keys page` entry between `i` and `u`, a command of ids only, so story 1's format pin holds), and `?` in the tables `sidenav` and `panes`, which open it and leave the table. With the old menu (before the vmConfig change) Ctrl+Space `s` or `p` then `?` already works; Ctrl+Space `?` needs story 1's binding.
- README's table is made by `tabrail-keys-page --md` (awk, `|` escaped) between two marker lines, and the test compares: a README out of date fails.
- Story 1's pins that changed for the `?` entry, named: `n0` is the table plus 3 (was 2), and the sections check reads `tabrail: i ? u r;`. No other pin of story 1 changed.
- The chat's right-click entries are story 3's: rows for them (and the `Review` entry) come with it; this story lists only keys.
- `src/` is touched (args.rs, main.rs, settings.rs, the new module): the spec chat runs the plain perf ABBA once; nothing is on the sidebar's path.

## Review Triage Log

Three reviewers (blind 13 findings, edge-case 14, verification-gap 1 gap and 5 others) and the advisor's passes, after the first green run. Duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Frozen sentence "wide characters measured as `width.rs` does" | low | noted (a wrong premise, the spec chat's word) | `src/width.rs` is the sidebar's column width, the repo has no character-width code anywhere; the page counts `chars().count()` like the sidebar, the panels and the settings page and cuts every line at the width; the list is checked to hold no wide character, so nothing wraps; no table, no new module |
| VG 2: `tabrail-panes-test-keys` pins the exact key set of the table `panes` and `tabrail-args-test` the usage text, both stale | high | patch | `?` is in the first's `want` (it sorts after `-`), `--keys FILE` in the second's usage string; both run and pass (31 and 11); neither is run by `cargo test` or the new test |
| VG 3: the 24-row case of story 1's menu test needs exactly the rows the menu has now; the next entry breaks it | low | patch | the client's height is derived (the menu's rows without headings plus two borders, from the stand-in's text), no number: a story-1 test edit, named |
| Edge 12: story 1's `?` entry is counted but its name and command are never compared | low | patch | `wk` in `tabrail-menu-test`'s letters check, beside `wi` and `wu`: a second story-1 test edit (the first two: `n0` is the table plus 3, the sections check reads `tabrail: i ? u r;`) |
| Blind 2 / Edge 7: only q, Esc and EOF restore the screen; a panic or a signal does not; `stty sane` replaces the user's own modes | medium | patch / noted | `Screen` saves `stty -g` and puts it back, with the screen, the mouse reporting and the cursor, on drop (a key, input that ends, a panic); pinned: a pane with `-echoe` keeps it (mutant `stty sane instead of saved modes` killed); a signal (TERM, HUP) is not handled (std only: no handler without a crate): noted |
| Blind 4: the width invariant is tested at sizes where no body line is cut; `run` and the tests build the body differently | medium | patch | `page()` is what `run` and the tests use; widths down to 5 with room above 0, at the top and at the end |
| Blind 3 / Edge 6: PageUp, PageDown, Home, End and Enter do nothing; no search; the quit hint is the first thing cut | low | patch (footer) / noted | the footer starts with `q Esc close` (unit test, the 40-column pane check; mutant `footer quit hint last` killed); the key reader drops longer sequences, so Space and `b` are the page keys and `g` and `G` the ends; Ctrl+C is `-isig`'s dropped byte, as in the settings page; a search is not in the story |
| Blind 6 / Edge 9: the Rust parse, the awk of `--md` and the shell lint disagree on a CR, WHERE and a key longer than the column; `no list:` says the same for a missing file and one with no rows | medium | patch | lint rejects a CR and a key over 26 characters (named by line, shown on a synthetic file; mutants killed); the page says `no list: PATH` for a file it could not read and `no rows in PATH` for one with no row; the Rust parse does not check WHERE on purpose (it draws what the file has: the test checks) |
| Blind 7: no command writes README's table; the group repeats on every row; the labels embed menu letters | medium | patch / noted | `tabrail-keys-page --readme [FILE]` splices the table between the marker lines (pinned on a scratch file; mutant `readme splice broken` killed), a group is named on its first row only (mutant `md repeats the group` killed); labels with `Ctrl+Space s` are text: no check ties them to the menu rows (noted) |
| Blind 8 / Edge 8 / VG 1: a binary older than the page closes the popup at once, unsaid; the not-built message is never run | medium | patch | the launcher asks the binary's `--help` for `--keys`; absent and old binaries get one message (`build tabrail first`), pinned with stand-in binaries and a stand-in tmux; mutant `old binary not probed` killed |
| Blind 9: the hand-kept `pane` rows disagree with the code (the settings page's arrows, Space and Esc; the corner's `i`, C-g, C-n and Esc) | medium | patch / noted | rows corrected after reading `src/settings.rs` and `src/corner/` (the corner's C-g and C-n are sent by `tabrail.tmux`'s hooks, not typed: the row says Esc only); the header and README say the rows of `pane` are kept by hand; a test that greps the panels' key literals has no table to map them to rows: noted |
| Blind 1 / Edge 3: no redraw on a resize until the next key; `stty size` is a fork per event | low | noted | the settings page is the same (it reads once); the size is read at each key so a resize is seen at the next one; the popup is human-speed |
| Blind 5: a cut description looks complete | low | noted | a hard cut at the width as in the sidebar and the panels; an ellipsis needs the width table the repo does not have |
| Blind 10: the menu's `s` and `p` hints do not say `?` | low | noted | those two entries' texts are story 1's pinned old-menu text (and the user's own file is compared to them): a change is the spec chat's call; README and CHANGELOG say where `?` is |
| Blind 11: `src/main.rs` rewraps two comments to stay at 100 lines | low | noted | the spec chat's word: free lines elsewhere rather than join the arms; the arms are as they were, 99 lines; a `modes.rs` dispatcher is a bigger change |
| Blind 12 / Edge 11: fixed sleeps, the `G` check names the last group, `nk > 30` is loose | low | patch / noted | the last group is read from the list; sleeps are the suite's style; `nk > 30` is a sanity bound next to the two-way comparison |
| Blind 13: the title row repeats the popup's own title and counts lines | low | noted | a page run in a pane has no border title; the count is of lines on purpose |
| Edge 1: `switch-client -T` without `-c` may take the hub's control client | low | patch | `-c` the first client that is not in control mode |
| Edge 2: a long `$TMPDIR` cuts the "no list" line of the 40-column pane | low | patch | the expected line only has to start with what is shown |
| Edge 10: a key longer than the 26-column cap misaligns its row | low | patch | the lint names it (as Blind 6) |
| Edge 11: the drift comparison hides a tabrail binding equal to tmux's default or one on `C-Space` | low | patch / noted | `tabrail*.tmux` may not bind `C-Space` (the test's own binding is the user's: checked, mutant `tabrail binds C-Space` killed); a binding equal to tmux's own default is no change of tabrail's by definition |
| Edge 13: the 155 mouse bindings are left out, only counted | low | noted | README says so and the number is pinned (`== 155`, tmux 3.8): a change shows in the diff |
| Edge 14: "none over 100 lines" against README, AGENTS.md and CHANGELOG | low | noted | the docs are exempt (AGENTS.md); `src/main.rs` is 99, every other file of code or test is under 100 (`tabrail-keys.list` 75) |

## Verification record

On the tree that is pushed (one commit on the release tip `dc5455ebae427d5c84f76171eb0a6ca0fa68d1cf`):
- `test/tabrail-keys-test` (new): 13 ok, rc 0, no FAIL, her groups file's hash `d42e44bd9c47` the same around it. The other commands, one at a time with the hash around each, all rc 0: `cargo test --offline` 655 passed and 7 more (648 + 7 new in `keypage::tests`, one of them the pin the spec chat's mutant K5 asked for), `tabrail-menu-test` 39 (two story-1 pins edited for the `?` entry, a third for its name and command, the 24-row case derived: named in the log), `tabrail-panes-test` 31 (its `-keys` file's key set has the `?`), `tabrail-args-test` 11 (the usage text has `--keys FILE`), `tabrail-nav-test` 40, `tabrail-settings-test` 22, `tabrail-reader-test` 34, `tabrail-panes-menu-test` 6.
- Mutants of the pins on the real files, each through the whole keys test (Rust ones rebuilt, `cargo test keypage` run as well, the file restored by `git checkout --` and the binary rebuilt), 28, all killed by real FAILs (a first mutant, `no stty sane`, was retired when the `Screen` guard replaced its line): a bind with no row; a row with no bind; a bind whose row is gone; a menu entry with no row; a menu row with no letter; a TAB turned into spaces; the mouse pattern widened to take `M-Up`; the strict mouse grammar without `Border`; the `?` bind of `panes` gone; `--md` without its `|` escape; no alternate-screen-off, no mouse-off, `stty sane` in place of the saved modes, no stty restore at all; a line not cut at the width; Space broken, `G` broken, Esc not leaving, the wheel not requested; the no-list line gone (only after its pin was strengthened: an empty screen line had satisfied the prefix test); the footer's quit hint last; the old-binary probe gone; the README splice broken; the lint without its CR and key-length rules; the group repeated on every row; the menu's `?` command without its client (through the menu test); a Ctrl+Space bound by `tabrail.tmux`. Both directions of the drift, the menu letters, README out of date and a shape of line not allowed are among them.
- Probes (tmux 3.8, throwaway servers): `list-keys` of a server that sourced `tabrail.tmux` against `-f /dev/null` differs in 44 keyboard bindings and 155 mouse ones (all of the mouse ones fit tmux's mouse-key names); `display-popup -E` of the page opens and closes with the wheel, `j G g q` and Esc; a session on the tabrail server gets a sidebar next to its pane (a 10 by 40 pane is 13 wide), one on a server without tabrail does not.
- The page makes no call of tmux once open (a counting stand-in first on PATH saw none), puts the alternate screen, the mouse reporting and the cursor back and the pane's own modes (`stty -g`) on q, on Esc and on input that ends, scrolls in a pane of 10 rows by 40 with nothing wider than 39.
- Scrub of the added lines and the PR text against the real-name files and the pattern list: see the PR; frozen block `2675afabc1aa` untouched; every file of code or test is under 100 lines (`src/main.rs` 100, `tabrail-keys.list` 75); `tabrail.tmux` unchanged, `src/` touched (args.rs, main.rs, settings.rs, the new `keypage`): the plain perf ABBA is the spec chat's.
- Not run by me: the vmConfig change (Ctrl+Space `?` in her own menu needs story 1's binding), the plain perf ABBA, a signal (TERM, HUP) at the page, a resize of the popup while it is open, a tmux other than 3.8, two attached terminals.

