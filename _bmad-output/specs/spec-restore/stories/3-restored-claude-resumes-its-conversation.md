---
title: 'Restored Claude tabs resume their own conversation'
type: 'feature'
created: '2026-12-19'
status: 'in-progress'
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
- `tabrail-claude-resume CMD...`: the pane's own name from `tmux display -p -t "$TMUX_PANE" '#S:#I.#P'`, the line in the file, then it runs `CMD... --resume ID`, else `CMD... --continue`; if the first exits non-zero within 5 seconds (an id Claude no longer has) it runs `CMD... --continue` once, never a loop; arguments are passed as an argv (`CMD` is `claude`; the proxy comes from the shell that typed the line, see the vmConfig entry), never through `eval`. The file missing or unreadable is today's behaviour (`--continue`).
- The save hook is added beside `tabrail-groups-keep save; tabrail-dash save` in `tabrail-resurrect.tmux` under the same "a hook set by hand is left alone, one of ours from an earlier version is replaced" rule (read that file's comment: the old exact value must be recognised as ours).
- vmConfig, last: `~/Dev/vmConfig/tmux.conf:91`, the entry `"~^claude( --(continue|resume)|$)->withproxy claude --continue"` becomes `"~^claude( --(continue|resume)|$)|tabrail-claude-resume->withproxy ~/Dev/tabrail/tabrail-claude-resume claude"`: resurrect types the strategy into the restored pane's zsh, where `withproxy` is a shell function (`~/Dev/vmConfig/.zshrc`, no file on disk), so it comes first and the helper runs under it with the proxy environment, no `withproxy` file and no copy of its lines; and the helper stays Claude's parent (the fallback needs it), so the next save records the pane's first child as `bash .../tabrail-claude-resume claude`, which the second alternative matches (resurrect matches a `~` entry as `[[ full_command =~ (MATCH) ]]`), or the tab would come back once and as a bare shell after the second reboot; `lde/` branch, PR, `gh pr merge --merge`, `git switch main && git pull --ff-only`, her `tabrail-groups.conf` untouched (hash around it). A tmux.conf test (`grep`) that the entry names the helper, and the test checks that the line a save writes for a restored pane (the first child `bash .../tabrail-claude-resume claude`) matches the entry's match part, read from the file, with `[[ =~ ]]`, and that the helper runs under a `withproxy` that is an exported bash function in the test's shell, never an executable on PATH (a stub executable would pass where the real function-only `withproxy` fails).
- Tests on a throwaway server with a stub `claude` (a script that writes its argv to a file and stays) and fake records in an isolated `CLAUDE_CONFIG_DIR`: two panes in one folder get their own two ids after a save, a kill-server and `resurrect`'s restore script (or the helper called the way resurrect calls it, if the restore cannot run offline); a pane with no record gets `--continue`; a record of the reader bar, a malformed id, a missing file, an id the stub rejects (exit 1 at once): fallback to `--continue` once. No real `claude`, no real record of hers.
- README (how a tab's conversation comes back, the file, the vmConfig entry as an example), AGENTS.md (the two scripts), CHANGELOG line and `Check:` bullet (two Claude tabs in one folder, a save, a restore: two conversations).

**Never:** a real `claude` or a real session record in a test, a change to tmux-resurrect or continuum, `claude --resume` without an id the record gave, reading a transcript.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Two tabs, one folder | two records, two ids | each pane `--resume ITS_ID` | N/A |
| No record | Claude exited before the save | `--continue` | N/A |
| Gone conversation | the id is rejected at once | `--continue` once | no loop |
| No file | first restore after the upgrade | `--continue` | N/A |
| Hostile record | id with a space, a newline or `;` | line dropped | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-groups-keep` (the model: save/load, where its file lives), `tabrail-resurrect.tmux` (hooks), `src/record.rs` (the record's fields, `tmux` ends in the pane id), `~/Dev/vmConfig/tmux.conf:88-92` (`@resurrect-processes`, `@continuum-restore`), `test/tabrail-groups-keep-test` and `tabrail-restore-test` (throwaway save/restore patterns), `README.md`, `AGENTS.md`, `CHANGELOG.md`.

## Tasks & Acceptance

**Execution:**
- [ ] `tabrail-claude-keep`, `tabrail-claude-resume`, `tabrail-resurrect.tmux` -- as above
- [ ] `test/tabrail-claude-keep-test` -- the matrix on a throwaway server
- [ ] vmConfig `tmux.conf` -- the entry (own branch and PR, last)
- [ ] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given two Claude panes in one folder with two session ids, when tmux-resurrect saves and restores, then each pane resumes its own id and a pane without a record continues.
- Given any failure to read or to resume, then the behaviour is today's `--continue`, once.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-claude-keep-test`, `tabrail-groups-keep-test`, `tabrail-restore-test`, then every `test/*-test`, one at a time; `~/Dev/vmConfig` clean but for her `tabrail-groups.conf` -- expected: no FAIL.
