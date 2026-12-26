---
title: 'The settings file and the settings page'
type: 'feature'
created: '2026-12-26'
status: 'ready-for-dev'
baseline_commit: '9e94cef'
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
- [ ] The file and its reader (Rust and a bash reader the gate scripts source), `--settings`, the three rows and the options list, the key and the menu entry, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (open the page, switch the menu off, restart the server, it is still off).

**Acceptance Criteria:**
- Given each row of the matrix, then the page and the file.
- Given a real key sent through the outer server, then the popup shows the page and `q` closes it.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-settings-test`, `test/tabrail-reader-test`, `test/tabrail-args-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
