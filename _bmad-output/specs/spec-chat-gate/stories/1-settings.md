---
title: 'The settings file and the settings page'
type: 'feature'
created: '2026-12-26'
status: 'done'
baseline_commit: '0936484a65addcc2b18df99f6884b7bff8d023b5'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/push-gate.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** features are switched by `@tabrail_*` options set in tmux.conf, which a tmux restart forgets and no page lists; the chat gate (SPEC CAP-2) needs defaults that survive a restart and a place to see what is on and what is missing (SPEC CAP-1).

**Approach:** tabrail's own settings file (`$XDG_CONFIG_HOME/tabrail/settings`, else `~/.config/tabrail/settings`; one `key value` per line, read by bash and Rust, a line it does not know kept on write; the format is yours to fix and document in README) and `tabrail --settings` (`Mode::Settings` in `args.rs`, `USAGE` and its tests): a page in a popup, one row per feature from a list the later stories each add an entry to. This story registers three rows, `Push gate` (value: the global push and merge default, blocked, once or allowed), `Chat menu` and `Review`, each `on`, `off` (her choice) or `needs X` (cannot work: `jq` and `lazygit` not on PATH, `hook not in settings.json` read from `$CLAUDE_CONFIG_DIR/settings.json`, with the command that fixes it). Below them the existing `@tabrail_ci`, `_git`, `_backup`, `_conn_ctl`, `_egress` and `_reader` read-only with their value or `not set`, and one line that the gate is not a security boundary. Up and Down or `j` and `k` move, Enter or Space switches a row on and off or cycles its value, `q` and Esc leave. Opened by a root key (never prefix: free Alt letters e, i, o, r) and by an entry in the empty-space menu.

## Boundaries & Constraints

**Always:**
- The file is written only by tabrail, atomically, on a change; a missing file is every default; a junk value reads as the default and the page still draws.
- A row that `needs` something cannot be switched on and says what and the command; the page never edits `settings.json` or her git config.
- Files under 100 lines; unit tests beside the modules; a new `test/tabrail-settings-test` (a sibling of the lib, as `tabrail-test-lib` is full) on a throwaway server with `XDG_CONFIG_HOME` and `CLAUDE_CONFIG_DIR` set to temp dirs; README (usage, the file, the key), AGENTS.md (the mode, the file, the key) and CHANGELOG with a `Check:` bullet.
- Synthetic names only.

**Never:** read or write her real settings file or `settings.json` in a test; a daemon; a new tmux call per redraw of the sidebar (the page is its own process).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Fresh | no file | the rows with defaults (gate on, push and merge blocked), no file made until a change | N/A |
| Switch | Enter on `Chat menu` | off, the file has it, the page shows it | write fails: the row says so, the file untouched |
| Cycle | Enter on the push default | blocked, once, allowed, blocked | N/A |
| Needs jq | PATH without `jq` | `Push gate` says `needs jq`, Enter does nothing | N/A |
| Hook missing | settings.json without the gate's entry | `needs hook in settings.json` and the setup command | N/A |
| Hook present | the entry there | the row is on | N/A |
| Options | `@tabrail_ci` set, `@tabrail_git` unset | its value; `not set`; no key changes them | N/A |
| Restart | kill and start the tmux server | every value still there | N/A |
| Junk | a line with a value it does not know | read as the default, the line kept | N/A |

</frozen-after-approval>

## Code Map

- `src/args.rs` (`Mode`, `USAGE`, `classify`, `args/tests.rs`), `src/main.rs` (dispatch), `src/conn.rs` and `src/conn/select.rs` (a page with a `Select`), `src/input/keys.rs`, `tabrail-name` and `tabrail-move` (a popup with `display-popup -c CLIENT -B -E`), `tabrail-keys.tmux` and `tabrail.tmux` (116 lines: one `source-file` line, nothing else), `src/menu.rs` (the empty-space menu), README's Files table.
- Tests: `src/settings/tests.rs`, `src/args/tests.rs`, `test/tabrail-settings-test`.

## Tasks & Acceptance

**Execution:**
- [x] The file and its reader (Rust and a bash reader the gate scripts source), `--settings`, the three rows and the options list, the key and the menu entry, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (open the page, switch the menu off, restart the server, it is still off).

**Acceptance Criteria:**
- Given each row of the matrix, then the page and the file.
- Given a real key sent through the outer server, then the popup shows the page and `q` closes it.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-settings-test`, `test/tabrail-reader-test`, `test/tabrail-args-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

- **Shape.** `tabrail --settings` (`Mode::Settings`, `USAGE`, its tests, the pinned usage line of `test/tabrail-args-test`) is a process of its own in a popup, no hub and no sidebar: `src/settings.rs` the keys and the loop, `settings/file.rs` the file, `rows.rs` the row list (a feature adds a `Row`), `env.rs` what it reads of the machine once (PATH for `jq` and `lazygit`, `$CLAUDE_CONFIG_DIR/settings.json` as a text, six `tmux show-options -gqv`), `page.rs` the lines. `tabrail-settings CLIENT` (bash) opens the popup; Alt+i in `tabrail-keys.tmux` and `Settings…` in the empty-space menu (`menu.rs`) run it; `tabrail-settings-read` is the bash reader. `main.rs` stays at 100 lines: `mod settings;` and one dispatch arm, paid for by merging its `use` lines.
- **The key is Alt+i.** The story's "free Alt letters e, i, o, r" is out of date: `tabrail-dash.tmux` binds e and o (and v); zsh binds the rest but i and r. Alt+i; AGENTS.md's "v and e are free" now says r is the one left.
- **The file's format (fixed here for the five stories after this one).** `gate`, `menu`, `review` take `on` or `off`; `push` and `merge` (the global defaults) take `blocked`, `once` or `allowed`; `project URL PUSH MERGE` lines are the project defaults. The last line of a key wins (a write changes that line, so what is written reads back), a blank is a space, a tab or a CR (the bash loops set that `IFS` themselves; nothing else, so a no-break space joins a word in both), a value a key does not know reads as its default (`on`, `blocked`) and its line is kept, and every line it does not know (comments, `project` lines, a later version's keys) is kept by every write. A write reads the file again, so a hand edit made since the page opened is kept, and changes the key's line through a temporary file in the same folder and a rename (`create_dir_all` first; a symlinked file is written through to its target and its mode is kept); a file that is not UTF-8 or cannot be read is never written, and a write that fails changes neither the file nor what the page holds. The bash reader (`settings_get KEY DEFAULT [VALUE…]`, `settings_project URL push|merge`, the answer in `REPLY`, one `read` loop, no fork) reads the same file the same way; `test/tabrail-settings-test` puts one fixture (a duplicate key, junk, a CR, trailing blanks, a comment, a project line, an unknown key) in front of both and compares.
- **Readings of the matrix.** (1) The "value" of `Push gate` is two selectable lines under it, `push default` and `merge default`: the matrix's "Enter on the push default" needs a target of its own, and the gate's own Enter switches on and off. (2) A need beats `off` beats `on`: a feature that needs something reads `off` with the reason whatever the file says, and a key does nothing on it; a default (a value row) needs nothing, so it can be set before its gate works. (3) The reason is `needs hook in settings.json` as the matrix has it (SPEC CAP-1 says `hook not in settings.json`). (4) The hook is present where `$CLAUDE_CONFIG_DIR/settings.json` (else `~/.claude/settings.json`) contains the text `tabrail-gate check`: story 2's `tabrail-gate setup` must print an entry whose command has it. (5) The command shown under the rows is `<tabrail dir>/tabrail-gate setup`, which does not exist until story 2 (the release is one PR to main: no user sees the page before it does). (8) Only the user-level settings.json is looked at, from the popup's own environment (tmux's), not a project's or `settings.local.json`; README says so. (6) `Chat menu` needs nothing of its own, `Review` needs `lazygit`, `Push gate` needs `jq` and the hook. (7) An option that is empty or unset is `not set`, also where the panel has a default (egress).
- **Matrix rows to tests.** Fresh, Switch, Cycle, Junk, Options, Restart, Needs jq, Hook missing, Hook present: `test/tabrail-settings-test` (and `-more`) on a throwaway server through the real key, with unit tests under `settings/tests*` for each rule; a write that fails is a folder with mode 555 in the shell test (skipped as root) and a file where the folder belongs in the unit tests.
- **Not run:** the page on her real tmux or with her real settings.json, settings file or options; a popup narrower than 80 columns (lines are cut to the width `stty size` gives); a client smaller than the 21 lines of the page (the lines are cut at the popup's height, the legend first to go), a resize while the page is open.
- **Open for the spec chat:** nothing in stories 2 to 6 writes a `project` line (SPEC: go-live "sets" project defaults for two repos, and "only tabrail writes" the file): which story owns the writer, or does she write them by hand?

- **Verification (tree at the commit before this record, built `--release`):** `cargo test` 595 + 7 (574 + 7 at the baseline, 21 new: 5 in `settings/tests.rs`, 5 in `tests/file.rs`, 4 in `tests/rows.rs`, 7 in `tests/page.rs`), no warning of mine (the `legend` import in `ci/open.rs` is older). Shell tests one at a time, her groups hash `d42e44bd9c47` unchanged around each, on the build after the review patches: `tabrail-settings-test` 21, `tabrail-reader-test` 34, `tabrail-args-test` 11, `tabrail-nav-test` 40, `tabrail-scroll-test` 38, `tabrail-dash-test` 35, `tabrail-tab-drag-test` 47, `tabrail-group-drag-test` 24. `tabrail-perf-test 5 75`, ABBA, head against the release tip (0936484, built in a scratch worktree, since removed): switch/max 26/37, 28/60, 30/39, 26/34 ms (head, base, base, head), idle 0.65, 0.63, 0.65, 0.67 %, pss 52.6, 52.5, 52.5, 52.7 MiB, her groups unchanged each run: no regression. The empty-space menu gained two items and the page is a process of its own, so the sidebar's frame is untouched.
- **A near miss, fixed:** the first version of the "off tmux" check pointed `TMUX_TMPDIR` at a folder that did not exist, and tmux then falls back to `/tmp` and its default socket, the user's own. That check and a few probes made by hand while finding this ran a handful of read-only `tmux show-options` calls against that server; nothing was written or changed, and no value is recorded here. The folder now exists and is empty, and AGENTS.md says so.
- **Frozen block:** hash `179f52eecd3c` before and after.
- **Not run (as in the notes):** the page on a real tmux with her settings; a mutation run (the spec chat's).

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round, over the diff of `src`, `test`, the scripts and the three docs (68 kB).

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a symlinked settings file is written through (`canonicalize`): no test starts from a link (gap) | medium | patch | `tests/file.rs`: the link stays a link, the target holds the line, its mode (0600) is kept |
| the page writes from the snapshot it read at open: a second popup or a hand edit is silently lost (blind, edge) | medium | patch | `File::set` reads the file again and changes the key's line in what it finds; test with a project line added after load |
| a file that cannot be read is taken as empty, the first switch renames a one-line file over it (edge); a non-UTF-8 byte in a comment becomes U+FFFD, so "kept as it is" fails (blind, edge) | medium | patch | `File::load` marks such a file `locked` (not UTF-8, any read error but a missing file: a folder in its place in the test) and `set` refuses with the reason on the row; the bytes are tested unchanged, the shell test shows `not UTF-8` on the row |
| the bash `project` check has one line with valid values: last-line-wins and junk-value fall-through unpinned (gap) | medium | patch | the fixture has two lines for one URL (the later one with a CR), one with a junk value: `allowed`, `blocked`, junk is 1, another URL is 1, another kind is 1 |
| the bash reader's missing file, last line without a newline, HOME fallback and no-VALUEs paths never run (gap) | medium | patch | a check with a hostile caller `IFS` for each; a unit test for the final line without a newline |
| Rust splits on Unicode whitespace, bash on its IFS: a no-break space, a form feed, a CR between words read differently, and a caller's `IFS` changes bash (gap, blind, edge) | medium | patch | a blank is a space, a tab or a CR in both (`BLANK`; `local IFS=$' \t\r\n'` in both functions, which also dropped the CR trims); fixture line with a no-break space, unit test for the three |
| the CHANGELOG Check says `j` moves to `Chat menu`: it is the fourth row (blind, edge) | medium | patch | "`j` three times" |
| a failed `tmux show-options` reads `not set`, a lie (blind, edge) | low | patch | `(tmux did not answer)` where tmux exits non-zero; shell check off tmux with `TMUX_TMPDIR` at an empty folder (a missing one made tmux fall back to the user's socket on the first run of this check: fixed, noted in AGENTS.md) |
| `needs` strings fail open on a typo; a value row with needs takes no key and says nothing (blind, edge) | low | patch | `Need` enum, `missing` is empty for a value row: one place decides |
| `stty size` answering `0 0` blanks the page (edge) | low | patch | falls back to 24x80 |
| the page leaves stty changed and clears the screen when run from a shell (blind, edge) | low | patch | alternate screen and `stty sane` at the end, as the panels and `chat/term.rs` do |
| the page reads PATH, CLAUDE_CONFIG_DIR and XDG_CONFIG_HOME from the popup, not the chat's (blind, edge) | low | patch | README says the page takes them from tmux's environment, as the hook will take its own: the one environment a popup has |
| hook detection looks at the user-level file only and matches a text anywhere in it (blind, edge) | low | patch | README says so; no JSON parse in a std-only build, and the story asks for `$CLAUDE_CONFIG_DIR/settings.json` |
| `project` lines have no writer, URL compared exactly (blind) | low | patch | README: written by hand for now, compared as written; the question stays open in the notes for the spec chat |
| the test guard stats `$HOME/.config/tabrail/settings` after overriding XDG_CONFIG_HOME; the isolation lives only in this test; the unit tests leave `/tmp` folders (blind) | low | patch | `test/tabrail-test-lib-settings` takes her path before the export and every later gate test sources it; a thread-local cleaner removes the unit tests' folders |
| `tabrail-settings` exits silently when tabrail is not built (blind) | low | patch | a `display-message` on the client |
| `settings_project` with another kind reads merge; a folder as the file aborts a `set -e` caller (edge) | low | patch | the kind must be push or merge; `-f` before `-r` |
| the test's restart loop passes at once on an empty pid (edge) | low | patch | `${ip:-x}` |
| `Push gate` is no value row and the story says three rows (edge) | low | dismiss | reading 1 of the notes: the matrix's "Enter on the push default" needs its own selectable line |
| `tabrail-gate setup` is a command that does not exist yet (blind) | low | dismiss | story 2 of the same release adds it, and the release is one PR to main; the CHANGELOG says the gate comes with the next stories |
| popup size is fixed, the footer is the first to be cut, the page does not follow a resize (blind, edge) | low | dismiss | 21 of the 22 inner rows, no later story of the spec adds a row; tmux clamps the popup to the client; a resize of a popup is not a thing she does |
| six `tmux show-options` forks at open; a multi-line value cut to its first line (blind) | low | dismiss | once, when a popup opens; an option of a command is one line |
| `Settings…` only in the empty-space menu: a full list has none (blind) | low | dismiss | the story names that menu; Alt+i always works |
| `$D` unquoted in the popup command, a temporary file left by a hang-up, no fsync, a dangling link (blind, edge) | low | dismiss | the sibling popups (`tabrail-name`, `tabrail-move`) do the same; a window of milliseconds on a settings file that only holds defaults |
| the Alt+i binding sits in the tab-walking keys' file (blind) | low | dismiss | the story's code map names `tabrail-keys.tmux`; its header and the Files row say it |

