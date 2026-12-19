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
- `tabrail-claude-resume CMD...`: the pane's own name from `tmux display -p -t "$TMUX_PANE" '#S:#I.#P'`, the line in the file, then it execs `CMD... --resume ID` when the conversation's transcript, `$CLAUDE_CONFIG_DIR/projects/*/ID.jsonl` (else `~/.claude`), exists (the file's existence only, never opened), else `CMD... --continue`; it execs, so nothing of it stays between the pane's shell and Claude (Claude's own Ctrl+Z is a self-targeted SIGTSTP that a parent would hide from the shell, tmux's `pane_current_command` is `claude` only for the foreground process group's leader, and the next save records `claude --resume ID`); arguments are passed as an argv (`CMD` is `claude`; the proxy comes from the shell that typed the line, see the vmConfig entry), never through `eval`. The file missing or unreadable is today's behaviour (`--continue`).
- The save hook is added beside `tabrail-groups-keep save; tabrail-dash save` in `tabrail-resurrect.tmux` under the same "a hook set by hand is left alone, one of ours from an earlier version is replaced" rule (read that file's comment: the old exact value must be recognised as ours).
- vmConfig, last: `~/Dev/vmConfig/tmux.conf:91`, the entry `"~^claude( --(continue|resume)|$)->withproxy claude --continue"` becomes `"~^claude( --(continue|resume)|$)->withproxy ~/Dev/tabrail/tabrail-claude-resume claude"`: resurrect types the strategy into the restored pane's zsh, where `withproxy` is a shell function (`~/Dev/vmConfig/.zshrc`, no file on disk), so it comes first and the helper runs under it with the proxy environment, no `withproxy` file and no copy of its lines; the helper execs Claude, so the next save records the pane's first child as `claude --resume ID`, which the unchanged match part takes; `lde/` branch and PR, merged (`gh pr merge --merge`, then `git switch main && git pull --ff-only`) only when `test -x ~/Dev/tabrail/tabrail-claude-resume` holds on her live checkout (the live vmConfig is what her tmux.conf reads), her `tabrail-groups.conf` untouched (hash around it). A tmux.conf test (`grep`) that the entry names the helper, and the test checks that the line a save writes for a restored pane (`claude --resume ID`, the pane's first child, no helper left) matches the entry's match part, read from the file, with `[[ =~ ]]`, that `pane_current_command` is `claude` and the sidebar shows the tab as Claude's, and that the helper runs under a `withproxy` that is an exported bash function in the test's shell, never an executable on PATH (a stub executable would pass where the real function-only `withproxy` fails).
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
- [ ] `tabrail-claude-keep`, `tabrail-claude-resume`, `tabrail-resurrect.tmux` -- as above
- [ ] `test/tabrail-claude-keep-test` -- the matrix on a throwaway server
- [ ] vmConfig `tmux.conf` -- the entry (own branch and PR, last)
- [ ] README, AGENTS.md, CHANGELOG

**Acceptance Criteria:**
- Given two Claude panes in one folder with two session ids, when tmux-resurrect saves and restores, then each pane resumes its own id and a pane without a record continues.
- Given any failure to read, or a conversation Claude no longer has, then the behaviour is today's `--continue`, once.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-claude-keep-test`, `tabrail-groups-keep-test`, `tabrail-restore-test`, then every `test/*-test`, one at a time; `~/Dev/vmConfig` clean but for her `tabrail-groups.conf` -- expected: no FAIL.
