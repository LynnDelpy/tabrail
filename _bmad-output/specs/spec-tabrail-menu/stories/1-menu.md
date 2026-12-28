---
title: 'tabrail-menu, the sections and Ctrl+Space'
type: 'feature'
created: '2026-12-26'
status: 'done'
baseline_commit: '993a0f7a75e000442839185335428b73d83cf82a'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-tabrail-menu/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the Ctrl+Space menu is one flat list in vmConfig, tabrail's actions mixed with hers, no headings (SPEC CAP-1, CAP-4).

**Approach:** `tabrail-menu CLIENT PANE` (bash) builds a `display-menu` in the sections Chat (empty here: story 3), Tabs, Panes, Dashboard, tabrail and, where `@tabrail_menu_extra` names a file, Tools (that file's entries, in `display-menu` item syntax, one per line; a missing or unreadable file is no section). A heading is a greyed entry (`-` prefix). Each entry of today's menu keeps its letter and its command; the tabrail section adds the settings page (`tabrail --settings`, story 1 of the gate), restart the sidebars and reload the config (with the `tabrail-tmux restart` that `r` runs today); keys help is story 2. The menu opens over the current pane (`-x R -y P` as today) and costs at most three tmux calls. A test fails when two entries share a letter. `tabrail.tmux` is over 100 lines: at most one `source-file` line more, and none if the script needs none (vmConfig's binding calls the script).

## Boundaries & Constraints

**Always:**
- Today's letters and commands are kept (g o f w t Tab d n z s c m x y e r v b k p, C-Space sends the key on); a close keeps its confirm; new letters are plain.
- Her own tools never appear in this repo: the test's Tools file has synthetic entries.
- Files under 100 lines; bash, tested on a throwaway server through the outer server's Ctrl+Space, one test at a time, her groups hash around each; README, AGENTS.md (`@tabrail_menu_extra`), CHANGELOG with a `Check:` bullet that includes the vmConfig change she makes (the binding line and moving her entries into a file).

**Never:** edit her `tmux-menu.conf`; bind a prefix key; a daemon; a redraw of the sidebar.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Open | Ctrl+Space through the outer server | headings Tabs, Panes, Dashboard, tabrail (and Tools) | N/A |
| Letters | each of today's letters | the command today's menu runs | N/A |
| Duplicate | two entries with one letter | the test fails | N/A |
| Tools | `@tabrail_menu_extra` names a file of 2 entries | a Tools section with them | file missing: no section |
| No option | option unset | no Tools heading | N/A |
| Twice | Ctrl+Space in the menu | the key reaches the pane | N/A |
| Over the pane | the menu's place | over the current pane, not the sidebar | N/A |

</frozen-after-approval>

## Code Map

- vmConfig `tmux-menu.conf` (read only: the 20 items), `tabrail.tmux`, `tabrail-keys.tmux`, `tabrail-jump`, `tabrail-move`, `tabrail-panes`, `tabrail-dash`, `tabrail-tmux`; AGENTS.md's key pitfalls (root table, never prefix; a key driven through the outer server).
- Tests: `test/tabrail-menu-test` and, if the test lib is full, a sibling file.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-menu`, the sections, the Tools file, the letter check, README, AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row of the matrix, then the menu's items (read with `display-menu`'s own output through a test hook, or the captured screen).
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-menu-test`, `cargo test`, `test/tabrail-reader-test`, `test/tabrail-nav-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `tabrail-menu` (new, 58 lines: the script), `tabrail-menu-items` (new, 33 lines, sourced: the entries as tmux.conf text), `test/tabrail-menu-test` (79 lines; + `-size` 26, `-more` 62, `-panes` 14), README (a bullet, two Files rows), AGENTS.md (a bullet, one sentence of the pitfalls), CHANGELOG (a bullet and a `**Check (menu):**`). `tabrail.tmux` changes by no line: vmConfig's binding calls the script. Nothing under `src/`: no perf run needed.

Readings (the spec chat's yes on all seven, with two adjustments, 2026-12-27):
- The letter split: the menu has what runs tabrail's or tmux's own commands, word for word as the old binding had it but for `c` and `x` below (`w Tab c m x s`, `v b k p y`, `d n z`, `r`, `C-Space`); the entries that run the user's own scripts and plugins are the Tools file's (the user's vmConfig change moves them there), and the test's Tools file is synthetic. The expected set in the test is the old binding's text for those 16 entries (14 as they were, `c` and `x` as deferred below), not a copy of the user's file; where `$TABRAIL_VMCONFIG` or `~/Dev/vmConfig` has `tmux-menu.conf` the test also compares each letter that file still has with the generated entry (read only, `c` and `x` left out as different on purpose, the letters that differ are all it prints, a letter it no longer has is no failure, no file skips).
- `Tab` (the tab tree) is `choose-tree -F "##{E:@tree_format}"`: `@tree_format` is the user's own format, so without it the tree has tmux's default look (README says so).
- New letters, plain and outside today's set: `i` the settings page (Alt+i's command, `run-shell -b … tabrail-settings '#{client_name}'`) and `u` restart the sidebars; `r` keeps its command (it reloads tmux.conf and restarts them as well). `?` is story 2's, the Chat entries story 3's. Headings are greyed entries (`-Tabs`), no separators between sections (a row each), none for Chat until story 3 puts rows in it; a separator in front of `send Ctrl+Space`, which belongs to no section.
- The whole menu goes to tmux as config text on stdin of `source-file -`, so the user's Tools lines are read by tmux as she writes them (braces, quoting, `##` levels, a `""` separator) and no bash code reads her syntax. Probed on 3.8 (throwaway servers, one at a time): stdin works; a parse error exits 1 and runs nothing; a `display-menu` with `-c CLIENT -t PANE -x R -y P` from a `run-shell -b` script opens, takes keys (`Tab`, a letter, `C-Space` twice reaches the pane); a first item named `-Tabs` is read as the option `-T abs` unless the items come after `--`.
- A Tools line tmux rejects: the whole text is rejected (nothing runs), so the script makes it again without Tools and a message says why (the first line of tmux's complaint, a format: `#` and `%` doubled); a third call, since the note is a `display-message` line of the same text (the frozen "at most three"); only tmux rejecting tabrail's own text costs a fourth, a message (a broken install, not a user's file). No Tools file (no option, missing, unreadable, empty, only comments, a folder) is no section and no message, nothing on stderr. A letter in her file that the menu already uses is the menu's (tmux takes the first match): README says so, the test's duplicate check is the user's check on a file of their own too.
- Height: tmux shows no menu taller than the client's rows minus two borders and says nothing (probed: a 24-row client shows 22 rows and not 23). The first `display -p` has `#{client_height}`: where rows + 2 do not fit, the headings are left out (the entries as before) and where not even that fits a message says how many rows it needs; the cut-over is pinned at the exact row (`tabrail-menu-test-size`).
- Two tmux calls (`display -p`, `source-file -`), pinned with the stand-in's log; no `sidebar-refresh`, no daemon. A key typed right after Ctrl+Space reaches the menu only once the script has made it: measured 27 to 35 ms from the key to the menu on the screen (six presses on a throwaway server through an outer one, polling `capture-pane`, so an upper bound); a letter typed in that gap reaches the pane, which the old binding (the key itself runs `display-menu`) did not have; README says so. A limit of making the menu when it opens, as the spec says.
- The test: a stand-in `tmux` in a folder of its own (logs its calls, keeps stdin of `source-file -`, `exit 0` at the end of every branch: a stand-in whose last command was a false `(( ))` exited 1 on success and showed up as the broken-Tools fallback) reads what the script makes; the real server (a root `C-Space` binding as vmConfig's PR gives, every key sent to the outer server) drives Ctrl+Space, `c y x s Tab i u`, a synthetic Tools entry (`g`, `set -g @tool-ran g`), `v b k p` (the same checks as `tabrail-panes-menu-test`, which skips once the user's menu file has no pane entries: left as it is), a broken Tools line, a missing file and a 24-row client. Never pressed: `r` (it sources the user's `~/.tmux.conf`), `d n z w m` (heavy or needing a Claude), any command of the user's own. Pressed and run: only tabrail's or tmux's own, and one synthetic Tools command.
- `c` and `x` are not word for word (the spec chat's word, 2026-12-27, after the automated security review of the commit): tmux's `menu_add_item` expands the formats of an item's command when the menu opens and the result is parsed as a command when the item is chosen, so `new-window -c "#{pane_current_path}"` and `confirm-before -p "kill-window #W? (y/n)"` put a folder name and a window name into command text. Shown on the old text: a folder named `x";set -g @pwned 1;display "y` made Ctrl+Space `c` set `@pwned` (and open the tab elsewhere), a window of that shape lost the prompt of `x`. Both formats are deferred with `##` (`new-window` and the prompt expand them when they run, as values never parsed), "runs the command it runs today" read as the same behaviour; `test/tabrail-menu-test` fails on any generated command that holds a format other than an id, the install dir or what `##` defers (seven shapes tried: `#{pane_current_path}`, `#W`, `#{window_name}`, `#T`, `#S`, `#{pane_title}`, `#(…)`) and drives both hostile names with real keys; the old text fails both pins. vmConfig's own two lines have the hole too and go away when her binding moves to `tabrail-menu`.

## Review Triage Log

Three reviewers (blind 13 findings, edge-case 13, verification-gap 3 gaps and 3 others), the automated security review of the commit (2) and the advisor's passes (4), all after the first full green run and the first 27 mutants. Duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Security review 1: `new-window -c "#{pane_current_path}"` in `c`: tmux expands an item's command when the menu opens and parses it when chosen, so a folder named with a quote and a `;` is command text | high | patch (the spec chat's word) | `##{pane_current_path}`; pinned with a hostile folder through real keys (shown failing on the old text: `@pwned` set, the tab opened elsewhere) and by a check that no generated command holds a user-controlled format; mutants `c undeferred`, `unsafe sees nothing`, `unsafe allows path`, `new entry with title` killed |
| Security review 2: `confirm-before -p "kill-window #W? (y/n)"` in `x`: the same with the window's name | high | patch (the spec chat's word) | `##W`; pinned with a hostile window name (the old text loses the prompt); mutant `x undeferred` killed |
| Advisor: the Tools fallback cost four tmux calls (frozen: at most three) | high | patch | the note (a Tools line tmux rejects, or rows that do not fit) is a `display-message` line at the top of the config text that opens the menu: normal 2, broken Tools 3, short client 2; only tmux rejecting tabrail's own text costs a fourth, its message (the spec chat: kept, a broken install); pinned in `-size` with the stand-in's call log |
| Advisor: moved Tools lines keep the same hole (`-d "#{pane_current_path}"`) | medium | patch (docs) | README and CHANGELOG say a format a folder or name controls needs `##` in a Tools command (no line of hers quoted); told the spec chat for the vmConfig change |
| Advisor: "first one wins" for a letter the menu already has was a claim | low | patch | a Tools entry on `c` is in `-more`: the menu's tab opens, the entry's option is not set |
| Advisor: the menu exists about 30 ms after the key | low | patch (measured, documented) | 27 to 35 ms on a throwaway server (upper bound); README, CHANGELOG, notes; the spec chat puts a quick-typing check in the vmConfig go-live |
| Blind 1 / Edge 1: the retry blames the Tools file for every rejection | low | patch | retried only for a parse error (`-:LINE:` first; probed: an unknown command and a wrong number of words, a name alone or a stray fourth word, are both one, `-:26: command display-menu: …`, so the key is not lost for them: pinned on the real server); any other complaint is one message with tmux's words, three calls; pinned; mutant `retry on any error` killed |
| Blind 2 / Edge 13: "always status 0" against `exit 1` on a bad call; the client regex stricter than tmux's names | low | patch | docs: status 0 for all that can happen in use; the client check rejects only `'` and control characters (the client goes in single quotes); `c;+,1` pinned as a client; mutant `client check gone` killed |
| Blind 3: the 30 ms gap is not in the CHANGELOG; two forks for `D` | low | patch (docs) / noted | CHANGELOG bullet and Check; the forks (`dirname`, `readlink`) are about 2 ms inside the measured 30; a swallowing key table is another design (not this story) |
| Blind 4 / Edge 10: the old letter list is gone; a collision with her file is unchecked | low | patch (docs) / noted | AGENTS bullet lists the menu's letters, `?` is reserved, her Tools letters are in no file of this repo (public repo); a `--check` of her file is not asked for: first wins, README says so, `c` pinned |
| Blind 5 / Gap 6: the README's "tmux's default tree" without `@tree_format` | low | patch | probed on 3.8: with the option unset `choose-tree -F ""` shows rows with no text but their numbers; README and notes say that; the entry is today's text (the spec chat's yes) |
| Blind 6 / Edge 2 / Gap 3: after dropping Tools the headings are not recomputed; no test of a short client with a rejected Tools line | medium | patch | `fit` runs again after Tools are dropped (headings come back at 28 rows, stay out at 24, both pinned); trimming her entries or splitting sections to fit more is not done: the note says how many rows are needed; mutants `no refit after tools`, `retry keeps headings` killed |
| Blind 7: a mis-set path is silent | low | noted | the spec chat's word: a missing or unreadable file is no section and no message |
| Blind 8: inline comments, multi-line braces and a trailing escaped backslash in a Tools line | low | patch (docs) | README: one line is one item, no `#` after an item, no `{ … }` over several lines; CRLF and a missing final newline pinned (`tools3`; mutant `no final newline` killed); a trailing escaped backslash is dropped once: noted |
| Blind 9 / Edge 9: the unreadable-file part fails as root | low | patch | `(( EUID == 0 )) ||` in front of that part; the stderr-empty and re-read parts of the check stay |
| Blind 10: fixed sleeps; `n0 == 18` | low | patch / noted | the count is derived from the table (the `?` of story 2 will not break it); fixed sleeps are the suite's style, the menu comes in 30 ms against waits of 350 to 800 ms |
| Blind 11 / Edge 5: branches without a test (`display -p` failing, a missing items file, no final newline, CRLF, `~user`, a relative path, a name starting `-`) | medium | patch / noted | `display -p` failing (one call, nothing opens, status 0), a missing `tabrail-menu-items` (one message, status 0), no final newline and CRLF are pinned (mutants `display failure ignored`, `items guard gone`, `no final newline` killed); `~user`, a relative path (read from the folder tmux runs it in) and a Tools name that starts with `-` (a greyed entry of hers) are noted |
| Blind 12: `r` is not behaviour-tested, the comparison is a copy | low | noted | never pressed (it sources the user's tmux.conf); the old binding's text is the oracle, and her real file while it has the lines (`vmdiff`, pinned with a fake file) |
| Blind 13: stale references (README "The menu", line counts) | low | patch | the headers cite the README's menu bullet; counts below are of the final tree |
| Edge 3: a note is dropped when CLIENT is empty | low | noted | a note needs a client to show on: with none there is nothing to show it on (probed: `display-message` with no client, or a client that is not there, is a silent no-op even in a text), and the binding always passes the client |
| Edge 4: a client narrower than the longest item shows nothing | low | noted | a client under about 45 columns; not in the spec |
| Edge 6: the redirect order of the Tools read | low | patch | `2> /dev/null < "$extra"`: a file that went between the test and the read says nothing; a race, not pinnable |
| Edge 7: a hung mount holds the read | low | noted | the script is `run-shell -b`: only the menu is late, no frame waits |
| Edge 8: a failed `c` makes the test kill the first tab | low | patch | `kw` never kills the first tab |
| Edge 11: four calls on the failure path | low | noted | the spec chat's word: tmux rejecting tabrail's own text (a broken install) says so, the only 4-call case |
| Edge 12: `c` and `x` differ from the frozen "word for word" | medium | noted | the spec chat's word (see the first rows); README and CHANGELOG say "same behaviour, two formats deferred" |
| Gap 1: no test ties an entry to its heading | medium | patch | `sect()` lists the keys under each heading and the last entry; mutant `sections swapped` killed |
| Gap 2: the cut-over is pinned only against the script's own count | medium | patch | a real pair at rows + 2 and rows + 1 (outer window resized): headings, then none and every letter; mutants `cut-over off by one`, `real limit pair` killed |
| Gap 4: `vmdiff`'s first grep matches `b\|` inside `Tab\|` | low | patch | anchored; a fake file pins it (`b` differs after a `Tab` line); mutant `vmdiff unanchored` killed |

## Verification record

On the tree that is pushed (a commit on the release tip `993a0f7a75e000442839185335428b73d83cf82a`, then the merge of the two commits that moved that branch (spec notes only), then a second commit with the real-server pin for a Tools line of the wrong length; the code is the same as in the tested tree):
- `test/tabrail-menu-test` (new): 39 ok (37 on the first tree, two pins added after the spec chat's mutants), rc 0, no FAIL, her groups file's hash `d42e44bd9c47` the same around it. The other commands of the story, one at a time with the hash around each, all rc 0: `cargo test --offline` 648 passed and 7 more (no change under `src/`), `reader-test` 34, `nav-test` 40, `panes-menu-test` 6 (it reads vmConfig's `tmux-menu.conf`, read only, and still finds its pane entries today; it skips once they are gone).
- Mutants of the pins, one at a time through the whole test (a work-tree edit, restored by `git checkout --`): 39, all killed by real FAILs (36 run before a dead readability guard was dropped from the Tools read, which touches nothing else; the mutants of that line and the newest one on the final code). A duplicate letter; Tools never and always shown; a heading renamed; a command changed; an extra tmux call; `-t` aimed elsewhere; the cut-over off by one (in the script's count and at tmux's real limit); no fallback, a retry on any error, no refit after Tools are dropped, a retry that keeps the headings; the note's `#` and `%` not doubled, the note lost; no `--`; no tilde, blank and `#` lines kept, the backslash kept, no final newline, the redirect order; the end of the menu without a separator; no `-c`; a client check gone; `C-Space` and the settings command changed; `c` and `x` undeferred, the format check blind, the format check allowing the folder, a new entry holding `#T` (two files); the sections swapped; the items guard gone; `display -p` failing ignored; the vmConfig comparison unanchored; a retry guard too narrow for a Tools line of the wrong length. One earlier mutant, a readability guard, was equivalent once the redirect order was right (the read fails silently either way): the guard is gone and the order is the mutant. 27 more on the first tree, all killed, before the review (the two injection pins shown failing on the old text).
- Probes (tmux 3.8, throwaway servers, one at a time): `source-file -` reads stdin and exits 1 with nothing run on a parse error; a `display-menu` from a `run-shell -b` script with `-c CLIENT -t PANE -x R -y P` opens and takes `Tab`, a letter and `C-Space`; items must follow `--`; a menu of 22 rows shows on a client of 24 rows and one of 23 does not; `choose-tree -F ""` shows empty rows; a `display-message` line before `display-menu` in the same text shows with the menu; the menu exists 27 to 35 ms after the key.
- Scrub of the added lines and the PR text against the real-name files and the pattern list: see the PR; frozen block `261f3919e732` untouched; every file of code or test is under 100 lines (`tabrail-menu` 58); `tabrail.tmux` and `src/` are unchanged, so no perf run.
- Not run by me: the vmConfig change itself (the binding, the Tools file with her own entries: hers, a vmConfig PR), a command of her own, `r` (it sources her tmux.conf), `d n z w m` pressed for real (compared as text; the dashboard and the tab jump have their own tests), two attached terminals, a tmux other than 3.8, a client under 45 columns.

