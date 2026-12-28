---
title: "The chat's menu and key"
type: 'feature'
created: '2026-12-26'
status: 'in-review'
baseline_commit: '5b7b048648722df22ec6a34caf95820716dcc68e'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/push-gate.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the values exist (story 2) but only a shell sets them (SPEC CAP-5).

**Approach:** the right-click menu of a tab whose pane runs Claude (`Tab.claude_any`) gets entries for `Push` and `Merge`: blocked, once, allowed and `default` (the chat has no value of its own: the project's line or the file's value decides; marked where the pane has no option), the chat's current one marked, below a separator and after the existing entries (their order unchanged). An entry runs `tabrail-gate set KIND VALUE PANE` with the chat's pane (story 2 wrote `set` for three values: this story adds `unset`, which unsets the pane option, the way back from a merge's once that left `blocked` behind): the only one that runs claude, else `Tab::jump_pane()` (a split tab with two Claudes: the winner as `tabrail-jump` picks it); a tab with no Claude has no entry; the `Chat menu` row off (story 1) has none. The menu text carries the current values, so the sidebar reads the chat's `@gate_push` and `@gate_merge` through the frame's one `list-panes` ask (two more fields, kept on the `Tab` for that pane) and rewrites the row's menu file when they change. A root key (never prefix) opens a small chooser popup in the style of `tabrail-pick` for the current tab's chat with the same eight choices.

## Boundaries & Constraints

**Always:**
- Names go through `menu::clean`; the entries are tmux `{ }` blocks as the others; the menu files stay one per screen row (`menu.rs write`), so a scrolled list needs no offset.
- A tab with no Claude draws and menus byte for byte as before (the pinned menu tests); the new entries add no tmux call per redraw.
- The value is set on the pane, then `sidebar-refresh`; the next hook call reads it.
- Files under 100 lines (`menu.rs` is 95: the entries are a sibling file, `menu/chat.rs`); unit tests beside the module; `test/tabrail-gate-test-menu` with a real right click through the outer server and the menu file; README, AGENTS.md (fields, the key), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** an entry on a group or empty-space menu; a prefix binding; touching a pane of another tab.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Claude tab | right click on its row | the menu has the eight entries, the current ones marked | N/A |
| No Claude | a shell tab | the menu as before | N/A |
| Choose | `Push allowed` | the pane's `@gate_push` is `allowed`, the menu file marks it, the next hook call allows | N/A |
| Split | two Claudes | the entry acts on `Tab::jump_pane`, the other chat is untouched | N/A |
| Menu off | `Chat menu` off in the file | no entries | N/A |
| Key | the root key on a Claude tab | the chooser, the same eight | no Claude: a message, nothing set |
| Restart | tmux server restarted | the values are gone, the menu marks `default` and shows what it resolves to | N/A |
| Scrolled | the list scrolled by 10 | the menu is the row on screen's | N/A |

</frozen-after-approval>

## Code Map

- `src/menu.rs` and `src/menu/group.rs` (`for_row`, `Place`, `Files::write`, `clean`), `src/model.rs` and `src/model/tab.rs` (`FIELDS`, `Tab::jump_pane`, `record_pane`), `src/frame.rs` (`HEAD`, the field-count assert), `tabrail-pick`, `tabrail-jump` (the winner), `tabrail-keys.tmux`, `tabrail-mouse.tmux`.
- Tests: `src/menu/tests`, `src/model/tests`, `test/tabrail-gate-test-menu`, `test/tabrail-reader-test` (a real right click).

## Tasks & Acceptance

**Execution:**
- [x] The two fields on `Tab`, `menu/chat.rs`, the key and its chooser, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (right-click a Claude tab, choose `Push allowed`, `tmux show -pv -t PANE @gate_push`).

- [x] Test pins that story 3's mutants left open (tests only, in `test/tabrail-gate-test-git` or its siblings; no code of story 3 changes): `CLAUDECODE=0` and `CLAUDECODE=true` are not gated (only exactly `1` is); a repo hook file that is not executable is ignored as git ignores it (a commit under the env passes, no exec error from the dispatcher); `tabrail-gate setup` refuses, with one stderr line, where `tabrail-gate-hooks/hook` is not executable.

**Acceptance Criteria:**
- Given each row, then the menu file's text and the pane's option.
- Given a real right click through the outer server, then tmux's menu shows the entries.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-gate-test-menu`, `test/tabrail-reader-test`, `test/tabrail-split-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `src/menu/chat.rs` (the entries, `read`, `extend`; 76 lines) with `src/menu/chat/tests.rs` and `tests/label.rs`, `src/menu/chat/origins.rs` (the origin cache and its lookup thread, 100 lines) with `origins/git.rs` (the lookup) and `origins/tests.rs` (+ `tests/more.rs`), `src/menu.rs` (99 lines: `mod chat;`, an `origins` field in `Files`, two lines in `write`), `src/model.rs` and `src/model/tab.rs` (FIELDS 29 and 30, `Seat` per Claude pane, `Tab::chat`), `src/settings/file.rs` (`File::project`, `File::from_env`, `pub(crate) mod file`), `tabrail-gate` (`set KIND unset`), `tabrail-gate-pick` (the chooser) and its Alt+r binding in `tabrail-keys.tmux`. `frame.rs` is untouched and `main.rs` stays at 100 lines (two lines changed in place: `Files::new` takes this sidebar's `Event` sender and is built where the `Tmux` exists), `Place` unchanged (the item commands use `#{@tabrail_dir}` as `Settings…` does). Tests: `test/tabrail-gate-test-menu` (+ `-more`), `test/tabrail-gate-test-slow` (a `git` stand-in that takes 1.5 s), `test/tabrail-perf-test-claude` (`CLAUDES=N` for the speed test), `test/tabrail-gate-test-git-pins` (story 3's three pins), unit tests beside the module and in `settings/tests/file.rs`.

Readings (for the spec chat's yes):
- Eight entries, keys 1 to 8, after a separator and after `Close` (the existing entries unchanged); the frozen Approach says "six choices" and the matrix eight: eight (six predates `default`). A tick marks the current one; `default (X)` is ticked where the pane has no value of its own or one that is none of the three, and X is what `tabrail-gate value` gives with no pane for that repo (`File::project` mirrors `settings_project`: the last line of the URL decides, a junk value falls to the global one; `test/tabrail-gate-test-menu` compares the menu with the hook on a file with duplicates, junk and a CR).
- The chat is `Tab::chat`: the only Claude pane, else the pane `@claude_multi` names, else the first; its values and path come from the frame's one `list-panes` (two more fields), kept per Claude pane because the active pane of a split tab is often not the Claude. Three places state the rule now (`Tab::chat`, `tabrail-jump`'s awk, `tabrail-gate-pick`): the shell test drives the menu and the key (the flag, no flag, a flag that names the shell pane), a unit test pins `chat()` to `jump_pane()` for tabs of several panes, and `tabrail-jump` has its own tests.
- Where the repo's origin comes from: `git remote get-url origin` in the chat pane's directory (as `tabrail-gate` reads it, `insteadOf` applied), asked only for a Claude tab's path, never on the frame (the spec chat's perf run found the first version forking `timeout 2 git` per Claude tab in `Files::write`: +28 ms a switch with 10 Claude chats): `Origins::get` answers from what is kept and notes a path with no answer, or one over a minute old, as due; `start` looks the due paths of the frame up one after the other on one thread (`timeout 2 git`; serial, so that a switch being drawn is not met by two processes per Claude tab), sends the answers back and, if one is new or changed, a single `Event::Note` to this sidebar's own loop (not a tmux command: a reply on the link would be taken for the answer to whatever the loop asks) so one frame writes the menu files again. The old answer stays while a new one is fetched; until a path's first answer the entry reads `default` with no parenthesis (never a guess), ticked as default is. An answer of none is an answer (a `git` that gives none in 2 seconds, or does not start, is not: it leaves what was kept, and at first nothing, so `default` stays plain), a path in flight is not asked twice, a hidden sidebar draws no frame and so starts none. The settings file is read once per `Files::write`, and only where a Claude tab exists. The chooser resolves `default` in two processes of its own at once and lets them go after 0.4 s (plain `default` then): it forks `git` itself, so the sidebar's thread could not spare it; reading: the spec chat asked that the chooser not be held up by a slow git.
- `Chat menu` off hides the entries; Alt+r honours it too (a message, nothing set): asked of the spec chat. A tab with no Claude, and the dashboard, get none (the pinned menu tests pass as they were). Alt+r is the one Alt letter left (README, AGENTS.md: none now); Alt+r on a tab with no Claude says `no Claude in this tab` on the client.
- `tabrail-gate set KIND unset` takes the pane's option away (`tmux set -pu`); `project` still refuses it, `value` and `check` read a pane with none as always.
- The tests' settings file: every sidebar now reads it for its menus, and `tabrail-test-lib` exported no `XDG_CONFIG_HOME`, so every test that has a Claude tab would have read hers. First attempt, `XDG_CONFIG_HOME` at the test's folder in the lib, made a startup program of the login shell, which keeps its config there, run its first-time setup in every pane (reader-test failed: the pane's command was no longer the shell). Now `TABRAIL_SETTINGS` (a path that wins over `XDG_CONFIG_HOME`, in Rust and in `tabrail-settings-read`, as `TABRAIL_SSH_CONFIG` is for the ssh config) is exported by the lib; `tabrail-settings-test-more` runs its bash-reader cases with it unset.
- A menu taller than the terminal is refused by tmux: a Claude tab's menu is about 20 lines, so a window shorter than 22 rows gets no gate entries (Rename and Close stay; Alt+r has the eight). `default (X)` is for the repo of the chat pane's directory (an approximation of the hook, which goes by each command's directory, `cd` or `-C`, or the repo a merge names). The menu and the chooser do not look at the `Push gate` row (with the gate off the values are set and not read). The git lookup of the origin runs through `timeout 2`, an empty pane path is none, expired entries go when a new one is made.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap) over the diff of the code, the tests and the docs (79 kB), one round. The automated security review of the commit did not run (its credentials were refused, HTTP 401). Per the spec chat's rule for this release: a finding is acted on where it is a concrete miss, a crash or costs nothing (tests, docs); the rest are known limits.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `tabrail-gate-test-more`'s directory-in-place-of-the-file case no longer runs: the lib's `TABRAIL_SETTINGS` wins over its inline `XDG_CONFIG_HOME` (blind, edge, gap) | high | patch | `env -u TABRAIL_SETTINGS`, and the check reads the refusal's words; AGENTS.md says an inline `XDG_CONFIG_HOME=` is dead while the variable is exported |
| an empty pane path: `git -C ''` looks in the sidebar's own repo, and the chooser's `cd ""` stays where it is, so `default (X)` is another repo's (blind, edge) | medium | patch | empty is none in `Origins::get`; the chooser goes to `/` when the path is empty or gone, so the file's global value shows, as the menu does |
| the origin lookup: a sidebar hidden for a minute asks again for each Claude tab serially on the frame path, git has no timeout, the cache is never pruned, nothing tests that it is once (blind, edge, gap) | medium | patch | `timeout 2 git`, expired entries dropped on insert, the cost said in the doc comment; `-menu` has a counting `git` on the sidebars' PATH: lookups made, four more frames, none more |
| the perf test has no Claude tab, so the ABBA does not reach the menu path (blind, gap) | medium | patch | the counting-git check, and the PR says what the ABBA covers |
| the origin lookup is on the frame path: a sidebar shown after a minute runs `timeout 2 git` serially for every Claude tab inside `Files::write` (+28 ms a switch with 10 Claude chats, +60 ms with 20, a hanging git holds a frame 2 s a path; the spec chat's perf run, `CLAUDES=10`: switch 60/254 and 56/84 ms against 30/47 and 28/60, reader 69, 64 against 40, 39) | high | patch | `menu/chat/origins.rs`: the frame never forks or waits, a thread looks due paths up at once and wakes the sidebar's own loop once for new or changed answers, stale-while-revalidate, `default` plain until the first answer; pinned by 8 unit tests (first ask, in flight, none, stale, changed, batch, pruning) and `test/tabrail-gate-test-slow`; `tabrail-perf-test` takes `CLAUDES=N` from now on (`tabrail-perf-test-claude`) |
| a lookup that gave no answer (timeout 124, killed, did not start) was taken for "no origin": it replaced a good answer for a minute and woke the loop (one reviewer of the fix) | medium | patch | `origins/git.rs` returns `Err` for no answer; the thread keeps the old answer for it (nothing, at first: plain `default`, not asked again for a minute), no note; two unit tests |
| an answer was stamped when a frame took it, so a batch that waited in the channel while the sidebar was hidden read fresh for another minute (one reviewer of the fix) | low | patch | the thread stamps the end of its lookup; a unit test |
| a failed `thread::spawn` panicked the sidebar and left its paths asked for good (one reviewer of the fix) | low | patch | `thread::Builder`, the paths leave `asked` on an error |
| the "no note" assertions of the unit tests could run before a wrongly sent note (one reviewer of the fix) | low | patch | `quiet` waits 50 ms |
| a git stuck in uninterruptible I/O keeps `output()` blocked: its batch never answers, the paths stay asked and read plain `default` or their last answer for the sidebar's life; one slow path delays the answers of its batch up to 2 s (one reviewer of the fix) | low | dismiss | known limit: the synchronous lookup this replaces would have hung the frame itself; retrying a hung git every few seconds would leak a process each time |
| an origin note that comes more than 0.5 s into an open right-click menu clears `menu_open` and the 1 s tick repaints over it (one reviewer of the fix) | low | dismiss | known limit: every tmux notification does the same today; it needs a first answer or a changed origin to arrive then |
| the rename and right-click checks of `-slow` also pass on a synchronous lookup (the cache is warm then); the plain `default`, the label after and the chooser's time are what a synchronous one fails (one reviewer of the fix) | low | dismiss | stated: the first check is the discriminating one |
| `default (X)` is for the pane's directory, the docs say it is what the hook resolves (blind) | low | patch | README: an approximation, and where the hook differs |
| the chooser's ticks, the default row with a project line, and a pick of default are not asserted (blind, gap) | medium | patch | `-menu-more`: `✓` on the defaults with no file; own Push once ticked and `default (allowed)`, `Merge default (once)` from a project line; key 4 takes the option away |
| the key with no flag, and with a flag that names the shell pane, is not driven (gap) | medium | patch | `-menu-more`: Alt+r acts on the first Claude both ways, the second untouched |
| `File::from_env`'s precedence and its XDG and HOME branches are tested by nothing, as the lib exports `TABRAIL_SETTINGS` (blind, edge, gap) | medium | patch | `file::from_vars` is pure with a unit test; `tabrail-settings-test-more` runs the real page without the variable (XDG_CONFIG_HOME's folder, HOME's `.config`) and the bash reader's precedence and empty case |
| `project` refusing `unset` is unpinned (gap) | low | patch | two entries in the bad-call loop |
| an empty `CLAUDECODE` is in the pin's label and not in its loop (gap, edge) | low | patch | `empty` in the loop |
| `Tab::chat` and `jump_pane` are two statements of one rule (blind) | low | patch | a unit test pins them equal for tabs of several panes (a flag, none, a stale one) |
| the README says one separator and the code writes two (blind) | low | patch | reworded |
| the menu grows from 8 to 18 lines and tmux shows no menu taller than its client (blind, edge) | medium | patch | no entries in a window under 22 rows (unit test at 21 and 22), the key stays; README says so |
| the entries do not look at the `Push gate` row (blind) | low | patch | README says so |
| Alt+r shadows readline's revert-line, no undo in the CHANGELOG (blind) | low | patch | CHANGELOG: `unbind -n M-r`; the key file says it is the last free letter |
| `TABRAIL_SETTINGS` moves the gate's policy file past the speed bump; the `project` message did not name it (blind) | low | patch | README names it among what the speed bump does not see; the message names it |
| `set` rejects with a message that does not list `unset` (blind) | low | patch | the message says so for `set` |
| `unset` leaves a window's or global `@gate_push` that the format read inherits (edge) | low | dismiss | nothing of ours sets one (README, story 2) |
| non-UTF-8 values of `TABRAIL_SETTINGS`, `XDG_CONFIG_HOME`, `HOME` read as unset in Rust (edge) | low | dismiss | a path that is not UTF-8 in the environment is not one the page or the hook is expected to find |
| the frozen Approach says six choices for the key and eight are built (edge) | low | dismiss | a reading, in the notes: six predates `default`; asked of the spec chat |
| "every file under 100 lines" while `test/tabrail-test-lib` is 109 and the docs are long (edge) | low | dismiss | the story's files are under 100 (`menu.rs` 99); the lib and the docs were over before |
| the awk of `tabrail-gate-pick` skips a pane on any text in the four marks, the model on exactly `1`, and has no dashboard exclusion (blind) | low | dismiss | the marks are `1` or empty; a dashboard's panels never run claude, so none is found |

## Verification record

On the final tree: `cargo test --offline` 602 passed + 7 (595 + 7 before, 7 new unit tests), `cargo build --release --offline` ok (the one warning that was there). The shell tests one at a time with the groups file's hash `d42e44bd9c47` unchanged around each: `tabrail-gate-test-menu` 19, `tabrail-gate-test-git` 26, `tabrail-gate-test` 33, `tabrail-gate-test-forms` 25, `tabrail-settings-test` 22, `tabrail-reader-test` 34, `tabrail-split-test` 15, `tabrail-args-test` 11, `tabrail-nav-test` 40, `tabrail-scroll-test` 38, `tabrail-dash-test` 35, all rc 0, no FAIL. Matrix rows: Claude tab, No Claude, Choose, Split, Menu off, Key, Restart (the tmux server killed and started again, and `unset`: default ticked, with what it resolves to), Scrolled: each has a check in `-menu` or its `-more`; story 3's three pins are in `-git-pins`. A real right click through the outer server and the menu file; the chooser by the key through the outer server. Run only on throwaway servers and in scratch repos; no `settings.json`, git config or settings file of hers read or written. The perf comparison is in the PR. Not run: the menu on her real tmux, a client with fewer rows than the menu, mutants (the spec chat's).

After the spec chat's perf run (a second commit on b774960: the origin lookup off the frame path, and the points of one reviewer and of the advisor): `cargo test --offline` 613 passed + 7 (11 new unit tests: 10 for `Origins`, 1 for the plain `default`), `cargo build --release --offline` ok (the same warning). The shell tests one at a time, the groups file's hash `d42e44bd9c47` unchanged around each, all rc 0 and no FAIL. On the final tree: `tabrail-gate-test-slow` 7 (new: a `git` stand-in that takes 1.5 s: the menu file has the entries and a plain `default` at once, a rename shows after 7 ms and another row's right-click menu after 3 ms, the chooser opens after 495 ms with a plain `default`, the label `default (allowed)` and `default (once)` comes 1.5 s after the entries, one lookup for the path, by the shown sidebar and not by the two hidden ones), `tabrail-gate-test-menu` 19, `tabrail-args-test` 11, `tabrail-reader-test` 34, `tabrail-nav-test` 40, `tabrail-dash-test` 35, `tabrail-shown-test` 17. One commit earlier, before the lookups became serial and a first failed lookup became unknown (`origins.rs` and its tests only): the same seven and `tabrail-gate-test-git` 26, `tabrail-gate-test` 33, `tabrail-gate-test-forms` 25, `tabrail-settings-test` 22, `tabrail-split-test` 15, `tabrail-scroll-test` 38, `tabrail-perf-test-mem-test` 15 (it runs `bash -n` over `tabrail-perf-test-claude`). Not run by the builder: the speed test (the spec chat's ABBAs, plain and `CLAUDES=10`), the slow-`git` test against the synchronous lookup (the spec chat's mutants), and the rest of the list the spec chat ran at b774960 (colour, subgroup, the drag tests, tree, nest, ensure, timer-click, hist, jump, progress, folder).
