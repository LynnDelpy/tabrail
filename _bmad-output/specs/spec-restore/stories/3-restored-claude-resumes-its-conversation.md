---
title: 'Restored Claude tabs resume their own conversation'
type: 'feature'
created: '2026-12-19'
status: 'done'
baseline_commit: '311d22f4771d1adeb77be5a04a63812c747a80bb'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-restore/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** After a restore every Claude tab in one folder comes back with `claude --continue`, which picks the newest conversation of the folder: eight tabs, one conversation (GitHub issue #96, first comment).

**Approach:** The save writes, per pane, the Claude session id its record names; the restore types a helper that looks its own pane up in that file and runs the command with `--resume ID`, else with `--continue`.

## Boundaries & Constraints

**Always:**
- `tabrail-claude-keep save`: `tmux list-panes -a -F` for resurrect's name (`#{session_name}:#{window_index}.#{pane_index}`) and `#{pane_id}`, joined with the session records (`~/.claude/sessions/*.json`, or `$CLAUDE_CONFIG_DIR/sessions`: `"tmux":"8:@31.%126"` ends in the pane id, `"sessionId"`, `"kind":"interactive"`) into a file `SESSION:WINDOW.PANE<TAB>SESSION_ID`, written to a temp name and renamed, in the folder `tabrail-groups-keep` keeps its file in. The reader bar's `claude -p` (a record of another `kind` or a pane marked `@reader`) is no tab's conversation. A record read must not trust its content: a session id is `[0-9a-f-]{36}` or the line is dropped; names have no tab or newline.
- `tabrail-claude-keep load`, the hook resurrect calls between creating every pane and typing into them (`@resurrect-hook-pre-restore-pane-processes`, set by `tabrail-resurrect.tmux` under the same hand-set-is-left-alone rule): sets the pane option `@resume_claude ID` on each pane the file names (a line whose id is no id, or whose pane does not exist, is skipped; a pane the file does not name keeps what it has). Indices are exact then; a sidebar that `tabrail-tmux ensure` splits in before a slow shell has read its typed line shifts them, and a lookup by name at that moment loses the id or, with two Claude panes in a tab, swaps them.
- `tabrail-claude-resume CMD...`: the id of its own pane's option `@resume_claude` (read once, then unset; no `TMUX_PANE` or no `TMUX`: none), then it execs `CMD... --resume ID` when the conversation's transcript, `$CLAUDE_CONFIG_DIR/projects/*/ID.jsonl` (else `~/.claude`), exists (the file's existence only, never opened), else `CMD... --continue`; it execs, so nothing of it stays between the pane's shell and Claude (Claude's own Ctrl+Z is a self-targeted SIGTSTP that a parent would hide from the shell, tmux's `pane_current_command` is `claude` only for the foreground process group's leader, and the next save records `claude --resume ID`); arguments are passed as an argv (`CMD` is `claude`; the proxy comes from the shell that typed the line, see the vmConfig entry), never through `eval`. No option, or one that is no id, is today's behaviour (`--continue`).
- The save hook is added beside `tabrail-groups-keep save; tabrail-dash save` in `tabrail-resurrect.tmux` under the same "a hook set by hand is left alone, one of ours from an earlier version is replaced" rule (read that file's comment: the old exact value must be recognised as ours).
- vmConfig, last: `~/Dev/vmConfig/tmux.conf:91`, the entry `"~^claude( --(continue|resume)|$)->withproxy claude --continue"` becomes `"~^claude( --(continue|resume)|$)->withproxy ~/Dev/tabrail/tabrail-claude-resume claude"`: resurrect types the strategy into the restored pane's zsh, where `withproxy` is a shell function (`~/Dev/vmConfig/.zshrc`, no file on disk), so it comes first and the helper runs under it with the proxy environment, no `withproxy` file and no copy of its lines; the helper execs Claude, so the next save records the pane's first child as `claude --resume ID`, which the unchanged match part takes; `lde/` branch and PR, merged (`gh pr merge --merge`, then `git switch main && git pull --ff-only`) only when `test -x ~/Dev/tabrail/tabrail-claude-resume` holds on her live checkout (the live vmConfig is what her tmux.conf reads), her `tabrail-groups.conf` untouched (hash around it). A tmux.conf test (`grep`) that the entry names the helper, and the test checks that the line a save writes for a restored pane (`claude --resume ID`, the pane's first child, no helper left) matches the entry's match part, read from the file, with `[[ =~ ]]`, that `pane_current_command` is `claude` and the sidebar shows the tab as Claude's, and that the helper runs under a `withproxy` that is an exported bash function in the test's shell, never an executable on PATH (a stub executable would pass where the real function-only `withproxy` fails).
- Tests also show that two Claude panes of one tab keep their own ids when their shells are slow and a sidebar is split into the tab before they read the typed lines (the case a lookup by name loses), that `load` sets the option only on the panes the file names and leaves the others alone, and that the pre-restore hook is set and a hand-set one left alone.
- Tests on a throwaway server with a stub `claude` (a script that writes its argv to a file and stays) and fake records in an isolated `CLAUDE_CONFIG_DIR`: two panes in one folder get their own two ids after a save, a kill-server and `resurrect`'s restore script (or the helper called the way resurrect calls it, if the restore cannot run offline); a pane with no record gets `--continue`; a record of the reader bar, a malformed id, a missing file, an id whose transcript file is gone: `--continue` once. No real `claude`, no real record of hers.
- README (how a tab's conversation comes back, the file, the transcript-path assumption, the vmConfig entry as an example), AGENTS.md (the two scripts, why the helper execs), CHANGELOG line and `Check:` bullet (two Claude tabs in one folder, a save, a restore: two different conversations; the same one twice means the transcripts moved).

**Never:** a real `claude` or a real session record in a test, a change to tmux-resurrect or continuum, `claude --resume` without an id the record gave, opening a transcript (its existence is looked for), a helper that stays between the shell and Claude.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Two tabs, one folder | two records, two ids | each pane `--resume ITS_ID` | N/A |
| No record | Claude exited before the save | `--continue` | N/A |
| Gone conversation | the id's transcript file is gone | `--continue` once | N/A |
| No file | first restore after the upgrade | `--continue` | N/A |
| Hostile record | id with a space, a newline or `;` | line dropped | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-groups-keep` (the model: save/load, where its file lives), `tabrail-resurrect.tmux` (hooks), `src/record.rs` (the record's fields, `tmux` ends in the pane id), `~/Dev/vmConfig/tmux.conf:88-92` (`@resurrect-processes`, `@continuum-restore`), `test/tabrail-groups-keep-test` and `tabrail-restore-test` (throwaway save/restore patterns), `README.md`, `AGENTS.md`, `CHANGELOG.md`.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-claude-keep`, `tabrail-claude-resume`, `tabrail-resurrect.tmux` -- as above
- [x] `test/tabrail-claude-keep-test` -- the matrix on a throwaway server
- [x] vmConfig `tmux.conf` -- the entry (own branch and PR, last)
- [x] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given two Claude panes in one folder with two session ids, when tmux-resurrect saves and restores, then each pane resumes its own id and a pane without a record continues.
- Given any failure to read, or a conversation Claude no longer has, then the behaviour is today's `--continue`, once.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-claude-keep-test`, `tabrail-groups-keep-test`, `tabrail-restore-test`, then every `test/*-test`, one at a time; `~/Dev/vmConfig` clean but for her `tabrail-groups.conf` -- expected: no FAIL.

## Implementation Notes

- **The change:** `tabrail-claude-keep` (`save`, 78 lines: resurrect's name, a tab and the session id per pane that runs an interactive Claude, written to `$XDG_STATE_HOME/tabrail/claude` by rename; `load`: the pane option `@resume_claude` per line) and `tabrail-claude-resume CMD...` (22 lines: reads the option once, unsets it, execs `CMD --resume ID` when `$CLAUDE_CONFIG_DIR/projects/*/ID.jsonl` exists, else `CMD --continue`); `tabrail-resurrect.tmux` sets the post-save hook (the two earlier values recognised as ours) and the new `pre-restore-pane-processes` hook; `stories/3-vmconfig.patch` is the vmConfig change (entry `withproxy ~/Dev/tabrail/tabrail-claude-resume claude`, first alternative only, and the comments that said `--continue`), applied by the test to a copy of her `tmux.conf` where not applied, and the content of the vmConfig PR (open, **not merged** until `test -x ~/Dev/tabrail/tabrail-claude-resume` holds on her checkout: the live vmConfig is what her tmux.conf reads).
- **Three decisions changed the frozen text during the build, each with the spec session's authorization** (it edited or approved the lines and diffs them at review): (1) `withproxy` is a zsh function no script can call, so the entry types `withproxy HELPER claude` (spec session, before the build). (2) A helper that stays Claude's parent for an exit-status fallback was dropped: Claude's own Ctrl+Z is a self-targeted SIGTSTP (the 2.1.352 binary has the keybinding, `suspendStdin`, `resumeStdin`), so a parent hides the stop from the shell and the pane hangs (reproduced on a private tmux; a `CHLD` trap does not see a stop; `set -m` gets the orphaned group a SIGHUP on Ctrl+Z); a parent also makes tmux's `pane_current_command` (the foreground group leader's name) `bash`, which `src/model.rs` takes for a shell tab, and the next save records the helper, not `claude`. The helper execs instead, and "an id Claude no longer has" (`cleanupPeriodDays`) is decided by the transcript file's existence (every live record on this machine had its `projects/*/ID.jsonl`). The assumption is named in README, AGENTS.md and the CHANGELOG Check. (3) A lookup of the pane's name in the file when its shell reaches the typed line was replaced by `load`: `tabrail-tmux ensure` splits a sidebar into a window (pane 0, the others move up) before a slow shell has read what resurrect typed, so the name is another pane's: `--continue` at best, two Claude panes of a tab with their ids swapped (reproduced by the edge reviewer; the third restore cycle of the test shows it and fails on the old lookup).
- **Limits, documented, not fixed:** the transcript path (`projects/*/ID.jsonl`; if Claude moves it every tab gets `--continue`); a Claude whose session has no transcript yet (nothing typed) gets `--continue`, which can be another tab's conversation; the file is keyed by pane name and belongs to the latest save (a hand-set save hook that does not call `tabrail-claude-keep save`, an unwritable state dir, a window closed between resurrect's dump and the hook leave positions that no longer match: README says to call it from a hand-set hook); two tabs recorded with one id restore on one id; save and helper run in the server's and the shell's environment (`XDG_STATE_HOME`, `CLAUDE_CONFIG_DIR` must be the same for both); a Claude that is the pane's own process (no shell above it) is never recorded, as resurrect saves no child for such a pane; a record with a `parkedJobId` keeps the viewer's own `sessionId` (a record without one is dropped); the transcript glob spans projects.
- **The tests found, on the way:** my own `rec` helper passed `interactive` as the pid (the "newest wins" check could not fail; fixed and the mutants `ls`, `ls -tr`, no dedupe each fail it now); a test function named `id` shadowed `id -u` in the lib's `sock()`; a restored sidebar draws only while a client shows its session; `$(< file 2>/dev/null)` is an empty command, not a read.
- **Verification:** `cargo test` 372 + 7 (no Rust change); `test/tabrail-claude-keep-test` 28 ok (save, load, helper, hooks, entry, three real resurrect cycles); 17 negative controls in a scratch worktree, each failing the checks that guard it (old entry, no transcript check, helper that stays a parent, no save hook, no ancestry, reader kept, oldest wins, no dedupe, option kept, no pane guard, eval, not atomic, no restore guard, no id regex in save and in load, no load hook, load that clears); the previous lookup by name fails restore 3 (both panes `--continue`); the 45 tests one at a time (`args-test` 11, `restore-test` 11, `dash-test` 35, `slot-test` 33, `hub-test` 11, `groups-keep-test` 9, `reader-test` 34 among them), every one rc 0, no FAIL, none with zero checks, her groups file's hash `d42e44bd9c47` unchanged around each, and her `~/.local/state/tabrail/claude` never created; `tabrail-perf-test 5 75`: switch 27 ms, idle 0.67%, `ctl=1` (no source change).

## Review Triage Log

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Ctrl+Z in a restored tab hangs the pane: the parent helper never sees Claude's self-suspend (blind: medium) | high | patch | reproduced; the helper execs, no parent (decision 2); the Ctrl+Z hazard and the reason are in AGENTS.md |
| the save replaced the file unconditionally, also during a restore and after a failed tmux or write (blind, edge: low-medium) | medium | patch | no save while `@tabrail_restore` names a live process, none when tmux fails or a line cannot be written; mutants and checks |
| the vmConfig entry names a file her checkout lacks until the release is merged (blind, edge: process) | medium | patch | PR opened, not merged; the spec session merges it when `test -x` holds; CHANGELOG go-live order |
| the second alternative `\|tabrail-claude-resume` was unanchored: an editor on the script restored as Claude (blind, edge: low) | low | patch | gone with decision 2 |
| the pane's name looked up when its shell reaches the line: ids lost or swapped after an ensure split (edge: high for two Claude panes) | high | patch | `load` and `@resume_claude` (decision 3); restore 3 fails on the old lookup |
| `SECONDS`, signals and non-rejection exits made the 5 s fallback weak (blind, gap: low-medium) | low | patch | gone with decision 2 |
| `field` took the last match, `record.rs` the first; the pid `sed` likewise (blind, edge: low) | low | patch | bash regex, first match, no fork |
| the check "newest record wins" could not fail (my `rec` arguments; gap: high) | high | patch | fixed; two orders of file names, one line |
| "once, never a loop", the 5 s bound, the name's exactness, argv without eval, atomic rename, the `TMUX_PANE` guard had no check that could fail (gap: medium) | medium | patch | each has one now: `rej` log, exact-name mutant gone with the file lookup, `printf '[%s]'` argv, inode changes, current pane's option with no `TMUX_PANE`; the 5 s checks are moot |
| her state file compared by `ls -l` (flaky once her hook is live), `chmod 000` as root, a misleading failure without vmConfig or the plugin (gap: low) | low | patch | the test asserts its own `XDG_STATE_HOME` and `CLAUDE_CONFIG_DIR` are under `$T`; root skip; an explicit prerequisite message |
| a pid under another pane's shell, a pane of two sessions, the other pane's own record had no check (gap, edge: low) | low | patch | all three in the save checks; grouped sessions take the first name |
| cost per record: four forks (edge: low) | low | patch | the save forks nothing per record (regex, `/proc/PID/stat` for the parent) |
| the file is not tied to the snapshot it belongs to; stale positions after a hand-set hook or a renumber (edge: medium-low) | medium | document | limit above; README says a hand-set hook must call `save` |
| two tabs with one id; a session with no transcript yet gets `--continue` (edge: low-medium) | low | document | limits above |
| the glob ignores the cwd's project; a `[` in `CLAUDE_CONFIG_DIR` misses (edge: low) | low | document | fails to `--continue` or Claude's own error |
| save and helper environments can differ (edge: medium-low) | low | document | README |
| a parked viewer's record, a Claude that is the pane's own process, a `claude` shell function the bash helper cannot see (blind, edge: low) | low | document | limits above; the helper runs the PATH `claude` |
| the frozen text and the test disagreed on the saved line (gap: low) | low | patch | the frozen lines were edited with the spec session (decisions 1 to 3) |
| the sidebar mark was never read directly (gap: low) | low | document | `pane_current_command` is checked and the restored sidebar's rows show Claude's topic, which `name.rs` shows only for the `claude` flag |
