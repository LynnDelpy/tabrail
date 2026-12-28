---
title: "A chat's values and the Claude side of the gate"
type: 'feature'
created: '2026-12-26'
status: 'done'
baseline_commit: 'e691f1cdaae1dca03706cf96d25504b9843984fc'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/push-gate.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** nothing refuses a chat's `git push` or `gh pr merge`, and a chat has no setting of its own (SPEC CAP-2, CAP-3).

**Approach:** `tabrail-gate` (bash and `jq`, as vmConfig's `tmux-claude-state` is) with `check` (the PreToolUse hook: Claude Code's JSON on stdin, the Bash tool's `command` and `cwd`), `value KIND [PANE]` (the resolution of push-gate.md: the pane option, the project's line by `origin` URL, the file's global value, `blocked`; `$TMUX_PANE` unless a pane is named; no pane skips the first step), `set KIND VALUE [PANE]` (writes `@gate_push` or `@gate_merge` on the pane, then the `sidebar-refresh` buffer as `tabrail-act` does), `setup` (prints the PreToolUse entry for `settings.json`, never edits it; its command contains the text `tabrail-gate check`) and `project PUSH MERGE` (appends `project URL PUSH MERGE` to the settings file, URL this repo's `origin` exactly as `value` reads it, the folder made and nothing else of the file touched: the last line of a URL wins, so an append is the change; prints the line, exit 1 with one stderr line and nothing written for no origin or a value that is none of blocked, once and allowed). The resolution is a function in a file the next story's hook sources too. `check` parses the command into the forms of the companion's table (chained, `git -C`, `cd DIR &&`, `bash -c`, `gh api` PUT to `/merge`, `glab mr merge`), asks `value` once for a push or merge, and exits 2 with the companion's reason on stderr when blocked, 0 when allowed, 0 for `once` and consumes a merge's once (a push's once is the next story's). A command that is none of them exits 0 with no tmux call. No `jq`: exit 1 with one stderr line (a non-blocking error Claude Code shows), nothing refused. The page's `Push gate` row (story 1) reads this hook's wiring.

## Boundaries & Constraints

**Always:**
- Per-chat options are `@gate_push` and `@gate_merge` on the chat's Claude pane, never `@claude*` or `@pclaude*`; listed in AGENTS.md.
- The refusal text says to commit and leave the push to Lynn, and never how to change the setting.
- A feature switched off in the file passes everything and writes nothing.
- A push or merge costs one tmux call at most; a non-matching command costs none (a `tmux` stub in a folder of its own counts the calls).
- Files under 100 lines; tests on a throwaway server and scratch repos (a local bare remote), one at a time, her groups hash around each; README, AGENTS.md, CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** edit `settings.json`; read her real file; a daemon; push anywhere real.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Push blocked | `git push origin main`, value blocked | exit 2, reason on stderr | N/A |
| Forms | `git -C d push`, `cd d && git push`, `a; git push`, `bash -c 'git push'` | exit 2 | N/A |
| Merge | `gh pr merge 5`, `gh api -X PUT repos/o/r/pulls/5/merge`, `glab mr merge 5` | exit 2 | N/A |
| Not one | `git status`, `git pull`, `gh pr view 5`, `git merge x` | exit 0, no tmux call | N/A |
| Text | `echo "git push"` | the table's chosen outcome, pinned by a test | N/A |
| Allowed | value allowed | exit 0 | N/A |
| Once | merge, once | exit 0, then blocked at the next call | N/A |
| Two chats | pane A allowed, pane B blocked | each its own at the next call, no restart | N/A |
| No option | project line allowed for the origin URL | allowed; a worktree of the same repo too | N/A |
| Global | no pane option, no line, file says allowed | allowed | N/A |
| Restart | tmux server restarted | blocked again | N/A |
| No pane | no `TMUX_PANE` | the project line, else the global value | N/A |
| Project line | `project allowed allowed` in a repo, then `value push` there and in a worktree of it | the file has `project ORIGIN allowed allowed`, the folder made, the other lines as they were; allowed; another repo blocked | no origin or a junk value: exit 1, one stderr line, nothing written |
| Feature off | file says off | exit 0 for a push | N/A |
| No jq | PATH without it | exit 1, one stderr line | N/A |

</frozen-after-approval>

## Code Map

- `tmux-claude-state` in vmConfig (read only: a hook that reads Claude Code's JSON with `jq` and acts on `$TMUX_PANE`), `tabrail-progress` (a script that writes a pane option and checks its arguments), `tabrail-act` (`refresh`), story 1's settings reader (bash), AGENTS.md's tmux pitfalls (a pane's own option shadows the window's; `@claude*`).
- Story 1's file (README, AGENTS.md): lines `gate|menu|review on|off`, `push|merge blocked|once|allowed`, `project URL PUSH MERGE`; the last line of a key wins; a blank is a space, a tab or a CR. Its bash reader `tabrail-settings-read` (`settings_get KEY DEFAULT [VALUE...]`, `settings_project URL push|merge`, the answer in `REPLY`, no fork) is what `value` and `check` source. The page counts the hook as wired where `$CLAUDE_CONFIG_DIR/settings.json` (else `~/.claude/settings.json`) holds the text `tabrail-gate check` (`HOOK` in `src/settings/env.rs`), and its fix line says `DIR/tabrail-gate setup`: `setup` must print an entry that has the text. README, AGENTS.md ("its one writer") and the reader's header say only the page writes the file: change each to the page and `project`'s append. A test pins the page's hook check on the real `setup` output and on a settings.json that names `tabrail-gate` without `check` (a permission entry for `tabrail-gate setup`): not wired (the reviewer's loosened match `tabrail-gate` passed every test of story 1).
- Tests: `test/tabrail-gate-test` (and a sibling file for the forms), the lib's `sock()` and throwaway server.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-gate` (`check`, `value`, `set`, `setup`, `project`) and the resolution file, the forms table pinned by tests, README, AGENTS.md (the options, the file), CHANGELOG with the `Check:` bullet (the setup output, a blocked `git push` in a scratch repo through the hook by hand).

**Acceptance Criteria:**
- Given each row of the matrix, then the exit status, stderr and the tmux call count.
- Given two throwaway panes with different values, then each hook call reads its own.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-gate-test`, `cargo test`, `test/tabrail-settings-test`, `test/tabrail-reader-test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `tabrail-gate` (the dispatcher: `value`, `set`, `setup`, `project`, and `check` by sourcing), `tabrail-gate-resolve` (`gate_pane`, `gate_origin`, `gate_file`, `gate_value`: the one function the next story's hook sources too), `tabrail-gate-words` (the regular expressions that cut a command, `gate_unq`, `gate_join`, `gate_note`, `gate_named`), `tabrail-gate-self` (`gate_self`), `tabrail-gate-forms` (`gate_seg`, `gate_forms`), `tabrail-gate-check` (`gate_check`), all bash and `jq`, the sourced ones mode 644. Tests: `test/tabrail-gate-test-forms` and `-named` (no tmux server), `test/tabrail-gate-test`, `-dirs` and `-more` (a plain throwaway server, no sidebar), `test/tabrail-test-lib-gate` (scratch repos with a local bare remote, `hook`, a counting `tmux` in a folder of its own). A unit pin on `hooked` in `src/settings/tests/rows.rs` and, in `-more`, the page on the real `setup` output (wired) and on a settings.json that names `tabrail-gate` without `check` (a permission for `setup`, a bare-command hook) or none: not wired.

Readings the spec chat accepted before the build:
- The refusal says "commit your work and leave the push to the user, who reviews and does it themself": no name in a public repo, nothing about how to change the setting. A merge says the same of the merge.
- Probe, git 2.56.1, local bare remote: `git push --dry-run` runs the pre-push hook with its ref line, and a push that is `Everything up-to-date` runs it with empty stdin (companion and story 3 corrected by the spec chat). So `check` counts `--dry-run` as a push.
- Order of `check`: gate `off` in the file: exit 0 (no jq, no tmux); no `jq`: exit 1, one line, for any command; then a text match without jq (no `push` and no `merge` in the JSON: exit 0); then one `jq` call (tool, cwd, command, NUL-separated); input that is not JSON, or has no command: exit 1 and one line, a tool that is not Bash: exit 0.
- A once with no pane is `blocked` (nothing to spend it on); two merges in one command and a once: blocked, nothing spent; a pane's value is read as a tmux format, so a window's or global `@gate_*` would be inherited (nothing of ours sets one).

Readings of the build and the review, for the spec chat's yes:
- tmux: a push or merge is one `display -p -t PANE '#{pane_id}|#{@gate_KIND}'`, and for the one merge that spends a once, `\; if -F -t PANE COND "set -p -t PANE @gate_merge blocked"` in the same client call (COND is the pane's own `once`, and when the file's value is `once` also a pane value that is not `blocked` or `allowed`): the option becomes `blocked`, never unset (unset would fall back to a project line that may say `allowed`). A pane that tmux cannot answer for (no server, no such pane: `display` of a missing pane exits 0 with an empty id, found by a test, which is why the reply carries `#{pane_id}`) reads `blocked` for push and merge alike, whatever the file says. A pane option that is none of the three reads as not set. A push's once is let through and left for the pre-push hook (until it is wired a push `once` lets every push through). A merge's once is spent only where nothing else in the command is refused.
- Which repo: the origin URL is `git remote get-url origin` of the directory a form runs in (the JSON's `cwd`, followed through `cd DIR`, `git -C DIR`, a `( … )` or `$( … )` keeping its `cd` to itself, `pushd` and `popd` a stack of their own; a `cd` to a variable, `-` or `~user` leaves the command where it was), as `git remote -v` prints it (`insteadOf` applied), by one function for `value`, `check` and `project`. Every directory a push or merge runs in is judged by its own line, one tmux call each, and the strictest decides. A merge that names its repo (`-R X`, `--repo X`, `--repo=X`, `-RX`, a PR or MR URL, `gh api repos/O/R/…`, `GH_REPO=X`) gets the directory entry `@owner/repo` (the last two path parts of X, lower-case, `.git` and a trailing `/` dropped) and `settings_project_named` finds the last `project URL PUSH MERGE` line with a valid value whose URL ends in `/O/R` or `:O/R` (`https://h/O/R.git` and `git@h:O/R` match, `xO/R` and `O/R2` do not), else the global value; where no name can be read (`--hostname`, `GH_HOST`) the directory is `GATE_NODIR`, the global value (the spec chat's decision on review: its own merges are `--repo`, from a directory that is not always that repo's). A merge in a `for`, `while` or `until` (a depth: loops nest) or behind `xargs` counts twice (a once is refused, not spent; the repetition goes down into a nested `bash -c`, `eval` or `$(…)`, and a line is read where it names a loop, a subshell or `cd` as well as push and merge). Nested deeper than four levels counts as a push. Not followed: `--git-dir`, `GIT_DIR`, an `export`ed `GH_REPO`, a push to a URL that is not `origin` (a project is the directory's repo by its origin).
- The parse: words cut at `; & && || |`, newline, `(`, `)`, `$(` and a backtick, a redirection and its target dropped, quotes taken off one level at a time (`bash -c "bash -c 'git push'"` keeps the inner pair, `git pu''sh` and `$'push'` are `push`), `\`+newline joins lines, a line is read only where it names push, merge or cd (the text prefilters read it with quotes, backslashes and `$` taken out; a long text costs the square of its length); the first word that is no wrapper decides, and after a wrapper (`env`, `sudo`, `time`, `command`, `nice`, `timeout`, `xargs`, `nohup`, `exec`, `setsid`, `stdbuf`, `builtin`) its options and their values are passed over until `git`, `gh`, `glab`, a shell, `eval` or `cd` (`sudo -u root git push`, `env -u CLAUDECODE git push`). Chosen outcome for text: `echo "git push"`, `grep 'git push'`, `git commit -m "push it"` and a heredoc line that starts with `- ` are not counted; a heredoc body that names `git push` on a line of its own is (a false refusal, pinned). Not followed (README lists them, the pre-push hook catches the push): `popd -n`, a `pushd` inside a subshell, a `$(…)` in a `while` condition (known limits by the spec chat's decision), an alias, `find -exec`, a script that pushes, a shell that reads its commands from a pipe, a quote that runs over a newline.
- The speed bump (the spec chat's decision on review, `tabrail-gate-self`): `check` refuses, whatever the chat's value is and not where the gate is off, with `tabrail-gate: changing the gate is left to the user.` and nothing about how, a segment whose command word is `tabrail-gate` (any path) with `set` or `project` as its first word that is no option, a `tmux` segment with `set`, `set-option`, `setw` or `set-window-option` and a word that holds `@gate_`, and a redirection `>` or `>>` whose target holds `tabrail/settings`; by command word like the rest (`tabrail-gate "set"` refused, `echo "tabrail-gate set"` free), the text prefilters let `tabrail-gate`, `@gate_` and `tabrail/settings` through to the parser. A speed bump and no boundary: an editor tool, `sed -i`, `tee`, a script or another program pass it. A way back from a spent `once` (`set KIND unset` and a menu entry) is story 4's.
- `tabrail-gate` exits 1 on a bad call and on a usage error (never 2: to a PreToolUse hook that is a refusal); `project` refuses an origin URL with a blank (the line could not name it), a password or a token in it, a file that is not UTF-8, cannot be checked (no `iconv`) or is not a file (as the page does), and writes by append (one `printf`, a newline first where the last line has none): a page write that reads the file between the append's start and its rename can lose the line, as two page writes can. Nothing writes a way back from a spent `once` to "no value of the chat's own": `blocked` stays on the pane until a restart or `tmux set -pu`.
- `setup` needs `jq` (it builds the entry with `jq -n --arg`, the command through `printf %q`), prints JSON on stdout and one note line on stderr.
- Perf (no sidebar code changed, so no ABBA; 100 calls each on a throwaway server, a counting `tmux` stand-in): a `git status` call 3.4 ms (a bare `bash -c :` 1.4 ms), a `git push` 15 to 22 ms and a `gh pr merge` 18 to 20 ms over three runs (one `jq`, one `git`, one `tmux`), a 40 KB command that is one quoted word 0.15 s, 44 KB over 400 lines that all name push 1.6 to 1.7 s (each token costs a regex compile: the one place where a long text is felt, and far from Claude Code's hook timeout).

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap) and the automated security review of the commit (S, run six times; the spec chat froze the PR after the fourth and asked that a further round only add to this log), one round, over the diff of the scripts, the tests, `src` and the docs (59 kB).

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a `VAR=/path` before the command (`GIT_SSH_COMMAND='ssh -i /k' git push`, `GH_REPO=o/r gh pr merge 5`) hides it: the `*=*` test ran on the basename (blind, S) | high | patch | the assignment is tested on the whole word (`[A-Za-z_]*=*`); both forms are in the refused list |
| a wrapper's option and its value become the command word: `sudo -u root`, `env -u CLAUDECODE`, `nice -n 10`, `timeout -k 5 20`, `xargs -I {}` (blind, edge, S) | high | patch | after a wrapper everything is passed over until a command we know (`git`, `gh`, `glab`, a shell, `eval`, `cd`); all six forms and `time git push` are in the refused list |
| `gh pr -R o/r merge 5` puts the value of `-R` between `pr` and `merge` (blind, S) | medium | patch | `-R`, `--repo`, `--hostname` take their value out of the words (`-r`, rebase, does not); in the list, and `gh pr merge 5 -r` is a merge in the directory |
| `>` and `<` are word characters: `git push>log`, `2>/dev/null git push`, `>log git push` are missed (blind, edge) | medium | patch | a redirection (`GATE_RD`) and its target are no words of the command; four forms in the list |
| the text prefilters need the literal `push` or `merge`: `git pu''sh`, `git pu\sh`, `git $'push'`, `gh pr mer\ge` are missed although the parse would join them (blind, edge, gap) | medium | patch | both prefilters read the text with `'`, `"`, `\` and `$` taken out; `gate_unq` drops the `$` of `$'…'`; five forms in the list |
| the last push or merge's directory alone decides: `git -C a push; git -C b push` (blind, gap, edge, S) | high | patch | `GATE_PUSH_DIRS` and `GATE_MERGE_DIRS`, every directory judged, the strictest decides; `-dirs` has both orders |
| a `( … )` or `$( … )` leaves its `cd` behind (S) | medium | patch | a stack of directories at `(`, `$(` and `)`; `(cd ../repo-b; true); git push` is judged in the first directory, in `-dirs` |
| a `cd` to `$VAR`, `-` or `~user` makes a literal path with no origin: the global value then beats the project's blocked line (blind, edge) | medium | patch | such a `cd` leaves the command where it was; in `-dirs` from both repos |
| a merge that names its repo (`-R`, a URL, `gh api repos/O/R/…`) is judged by the directory's project line (S) | medium | patch | judged in `GATE_NODIR`: the global value; `{owner}/{repo}` is the directory's; in `-dirs` |
| `./tabrail-gate setup` prints `./tabrail-gate check`, which fails from Claude's directory and the page still says wired (blind, edge) | medium | patch | `D` is made absolute in `setup`; the forms test runs it as `./tabrail-gate` |
| a merge's once is spent although another refusal in the command applies (blind, edge) | medium | patch | spent only where no push is refused (`no == 0`), and the merge is not refused twice; `-dirs` has push blocked with a merge once. A declined permission prompt or another hook after ours cannot be known here |
| a heredoc line of `- git push …` counts (blind) | low | patch | no word of `-…` is a command: such a line is not counted (in the free list); the other false refusals of text stay allowed |
| a tmux failure ignores the chat's own value (blind, edge); and a gone pane reads as unset (found while testing) | high | patch | `display` of a pane that is gone exits 0 with nothing: the reply carries `#{pane_id}` and a pane that is not answered reads `blocked` for push and merge; tests with `%99` for both |
| nesting past four levels is let through (blind, edge) | medium | patch | counted as a push; a six-level nest and a three-level one in the forms test |
| the atomicity of a spent once is never tested (blind) | medium | patch | eight hooks at once on one once: exactly one exit 0 |
| `GATE_*_DIR` never tested with `-C` or `cd` under a project line (gap) | high | patch | `test/tabrail-gate-test-dirs` |
| a merge under a file's `allowed` or a pane's `allowed` over a file's `once` never run through the hook (gap) | medium | patch | two merges each, the option unset and `allowed` after |
| a pane option that is none of the three never written (gap) | medium | patch | `yes` and `maybe` by `tmux set`: the file decides, `value` says blocked, a file's once is spent on top |
| the no-tmux-call check of a non-form runs without a pane (gap) | medium | patch | five commands that only name push or merge under a pane: exit 0, no tmux call |
| `set` on a pane of valid shape that does not exist, `setup` with no jq (gap) | low | patch | `%99` is in the bad-call list, `setup` on a PATH with no jq says so on one line |
| the symlink branch of `$D` in `tabrail-gate` unexercised (gap) | low | patch | a call through a link in the forms test |
| a write that fails prints two stderr lines (edge) | low | patch | the write's own error is quiet, `die` says it once |
| no iconv means the UTF-8 check is skipped (edge) | low | patch | `project` refuses where it cannot check |
| an origin URL with a password is written to the file and printed into the chat (edge) | medium | patch | refused (`://…:…@`), nothing printed; in the bad-call loop of `-more` |
| a usage error is exit 2, a refusal to a hook: a hook wired without `check` refuses every call (edge) | medium | patch | usage is exit 1; the bad-call loop includes `nonsense` and the empty call |
| `time` is named in the README and unpinned (edge) | low | patch | `time git push` in the list |
| the README says one tmux call and one git for a push or merge; a command with both costs two (edge) | low | patch | README, AGENTS.md: per kind and repo in the command |
| the story-1 line of the CHANGELOG says a row only keeps its setting (edge) | low | patch | reworded: until the hook is wired |
| `gh api /repos/O/R/…` with a leading slash is not read as naming a repo (S, second pass) | low | patch | the slash is dropped before the test; in the forms and `-dirs` lists |
| `GH_REPO=o/r gh pr merge 5` names another repo than the directory's (S, second pass) | medium | patch | `GH_REPO=`, `GITLAB_REPO=` and `GH_HOST=` in front of the command judge the merge by the global value; an `export`ed one earlier is not followed (README) |
| a merge in a loop or behind `xargs` is one form that runs many times, so a once is spent on the first and the rest go through (S, second pass) | medium | patch | a merge in a `for`, `while` or `until` (up to `done`) or behind `xargs` counts twice: refused, not spent; `-dirs` |
| the text prefilter reads the JSON's `\\n`: `git pu\<newline>sh` is `punsh` there (S, second pass) | low | patch | the prefilter drops `\n` first; in the forms list |
| an origin URL with a token and no password (`https://TOKEN@host/…`) is written and printed (S, second pass) | medium | patch | any user part of an `http(s)` URL is refused; a repo in the bad-call loop of `-more` |
| `git push URL` or another remote than origin is judged by the directory's project (S, second pass) | low | dismiss | the spec's project is the repo by its origin; a push of that repo anywhere is that project's, and the pre-push hook is given the remote |
| a quote that runs over a newline (S, second pass) | low | dismiss | as the row above: read line by line, a push is counted where the quote could hide it |
| a line that starts a loop, a subshell or a `popd` but names no push or merge is skipped, so a merge in the loop below it counts once (S, third pass) | medium | patch | a line is read where it names `for`, `while`, `until`, `done`, `xargs`, a parenthesis or `cd` besides push and merge (`GATE_LOOK`); `-dirs` has the loop over four lines |
| the repetition of a loop or `xargs` is lost in a nested `bash -c`, `eval` or `$(…)` (S, third pass) | medium | patch | passed down as a fourth argument of `gate_forms`; `xargs sh -c` and a loop around `bash -c` in `-dirs` |
| `pushd` is `cd` and `popd` does nothing: the push after a `popd` is judged in the pushed directory (S, third pass) | low | patch | `pushd` stacks the directory and `popd` restores it; in `-dirs` with a subshell opened on its own line |
| a `popd` on a line of its own is not read (S, fourth pass) | low | patch | `popd` is in `GATE_LOOK`; in `-dirs` |
| a `done` inside a nested shell's text ends the repetition it inherited from an outer loop or `xargs` (S, fourth pass) | low | patch | the inherited repeat is kept apart from the loop the text opens itself: a `done` ends only the latter; in `-dirs` |
| a `popd` inside a `( … )` pops an entry of the outer `pushd` stack, which the subshell does not give back (S, fourth pass) | low | dismiss | contrived (a subshell that pops what its parent pushed, then a push in the parent); the stacks are saved as far as `cd` is, not as the shell's own |
| decision of the spec chat on review of c8e7664: a merge that names its repo is judged by the project line of that repo (its own merges are `--repo`, from any directory) | high | patch | `@owner/repo` and `settings_project_named`; `-named` has 16 forms through, 8 given the global value, a directory that is another repo's, and the global-allowed file |
| decision of the spec chat on review of c8e7664 (the question of the security review that said a chat can grant itself the push): a speed bump by command word | high | patch | `tabrail-gate-self`; `-forms` has 17 refused forms (the gate allowed), 15 free ones, the gate off, and `-dirs` the allowed chat with no tmux call |
| a nested loop: the inner `done` ends the outer loop's repeat (S, fifth pass) | medium | patch | a depth counter; `-dirs` has the nested loop with a once |
| `popd -n` and `popd +N` restore the directory like a bare `popd`, a `pushd` inside `( … )` is not restored by `)` (S, fifth pass) | low | dismiss | known limits by the spec chat's decision (README "not seen") |
| a `$(…)` in a `while` condition is parsed before the loop word is known (S, fifth pass) | low | dismiss | known limit by the spec chat's decision (README "not seen") |
| the last repo-naming word wins, and any word with `://` counts as naming one: a free-text option (`--body`, `-t`) that carries a URL, or two names that conflict, picks the repo that is judged (S, sixth pass) | low | dismiss | the spec chat's decision on review: speed-bump class, known limit (README "not seen"); a fix would skip the values of the free-text options and judge every name, the strictest deciding |
| a repo is its last two path parts: the host and the parent groups of `group/sub/repo` are dropped, so a line for another host with the same `O/R` matches (S, sixth pass) | low | dismiss | the rule the spec chat specified for the named match (`/O/R` or `:O/R` at the end of the URL): its decision, known limit (README "not seen") |
| a push `once` is let through and nothing spends it yet, so `set push once` means unlimited pushes (blind) | low | dismiss | the companion gives the spend to the pre-push hook (story 3); the README and CHANGELOG now say it |
| no way to clear a chat's value: a spent once leaves `blocked` on the pane over later project edits (blind) | low | dismiss | the story says the once is blocked at the next call and `set` takes the three values; a way back to "no value" is a question for story 4's menu, asked of the spec chat |
| the hook-wiring check is a bare text match (a `PostToolUse` entry, a permission `Bash(tabrail-gate check:*)`) (blind) | low | dismiss | story 1's reading, accepted: the user-level file holds the text `tabrail-gate check`; nothing is parsed |
| nothing stops Claude from running `tabrail-gate set` or `project`, or editing the option or the settings file, to grant itself the push (blind, S) | high as the review grades it | dismiss | the spec's non-goal ("the setting itself gets past it"), said in the README and on the page; a hook that refuses `tabrail-gate set\|project`, `@gate_` and the settings file in a Bash call is a speed bump a quote can pass: asked of the spec chat whether it should exist |
| a shell that reads its commands from a pipe (`echo 'git push' \| sh`, `bash <<< '…'`) (edge) | low | dismiss | not a form of the companion's table; listed under "not seen" in the README, the pre-push hook catches the push |
| `--git-dir`, `--work-tree`, `GIT_DIR` name another repo (edge) | low | dismiss | listed as not followed; the directory's project line applies; the pre-push hook sees the real repo |
| a line that ends in an escaped backslash joins the next line (edge) | low | dismiss | contrived (a command that ends a line with `\\` and pushes on the next); the join is a plain `\`+newline |
| `glab api -X PUT …/merge` and `glab mr accept` are not counted (edge) | low | dismiss | the companion's table has `glab mr merge` only; SPEC open question 1 is which further forms belong: asked of the spec chat |
| a quote that runs over a newline is read a line at a time (edge, S) | low | dismiss | the line-wise reading errs towards a push counted, and `foo' git push 'bar` across a newline needs a deliberate trick; the pre-push hook catches the push |
| the quadratic cost of one very long line and a hook timeout that does not block (edge, blind) | low | dismiss | measured: a 40 KB word 0.15 s, 44 KB over 400 lines naming push 1.6 s; Claude Code's timeout is far above |
| the parse of text that names `git push` on a line of its own is a false refusal (edge) | low | dismiss | the companion allows it; pinned as the table's chosen outcome |

## Verification record

On the final tree: `cargo test --offline` 595 passed + 7 (the same count as the baseline: the pins on `hooked` are assertions of an existing test), `cargo build --release --offline` ok (one warning that was there). The shell tests one at a time with the groups file's hash `d42e44bd9c47` unchanged around each: `tabrail-gate-test-forms` 18, `tabrail-gate-test` 33, `tabrail-settings-test` 21, `tabrail-reader-test` 34, `tabrail-args-test` 11, all rc 0, no FAIL. Matrix rows: Push blocked, Forms, Merge, Not one, Text, Allowed, Once, Two chats, No option (a worktree too), Global, Restart, No pane, Project line, Feature off, No jq: each has a check in `-forms`, `gate-test`, `-dirs` or `-more`. Run by hand, never on her tmux: the setup output and a blocked push through the hook are the throwaway-server tests above; `tabrail-gate` was never run bare. Not run: the hook inside a real Claude Code (it is wired at go-live), the settings page on her real tmux, mutants (the spec chat's).

