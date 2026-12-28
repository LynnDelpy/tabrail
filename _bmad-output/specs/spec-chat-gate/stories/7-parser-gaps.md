---
title: 'Parser gaps: an unreadable cd, a free-text option value, a function body'
type: 'feature'
created: '2026-12-27'
status: 'done'
baseline_commit: 'f85f6fe72ab13969e23fc1e6a4e84105721bb925'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/push-gate.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** three ways `tabrail-gate check` can judge a merge by the wrong project line or spend a `once` too few times (the automated security review of story 1 of the menu, 2026-12-27; SPEC CAP-2, speed bump: a false refusal is allowed, a missed merge is not).

**Approach:** (1) a directory the parser cannot work out (`cd` or `pushd` to a variable, `-`, `~user`, `$(…)`; `git -C` with such a word) is judged by the global value alone, as a merge that names a repo it cannot read is (`GATE_NODIR`), never by the line of the directory the command was in. (2) The repo of a merge comes only from `-R`, `--repo` (both spellings), `GH_REPO=`, a PR or MR URL as the first word after `pr merge` or `mr merge`, and the endpoint of `gh api`; the value of any other option (`--body`, `-f`, `--subject`, whatever takes a value) is skipped, so a text that looks like `owner/repo` or `repos/…` names nothing. A value after an option the table does not know names no repo either. (3) A merge or push in the body of a function definition (`f() { … }`, `function f { … }`) counts as one that may run more than once, as one in a loop does. README's list of what the gate does not see is changed to what it still does not see, and the three are no longer in it.

## Boundaries & Constraints

**Always:**
- Every form that was judged before is judged as before but these three: `test/tabrail-gate-test-forms` and the existing gate tests stay green without an edit to a line of theirs, except the ones that pin a behaviour this story changes (named in the triage log).
- Each of the three is pinned on code with and without the change: the pin fails on the old parser (shown).
- A false refusal is allowed, a missed merge is not: where the parser cannot tell, it refuses more, never less.
- Files under 100 lines (`tabrail-gate-forms` is split by job where it grows); README and AGENTS.md say what changed; CHANGELOG with a `Check:` bullet; synthetic repo names; one test at a time, her groups hash around each.

**Never:** a second parser or a new dependency; a change to a command that is not a push or a merge; the gate described as a security boundary.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Unreadable cd | project line `allowed`, global `blocked`, `cd "$X" && gh pr merge 5` | refused (the global value) | N/A |
| Readable cd | `cd /a/proj && gh pr merge 5` | judged by that directory's line, as before | N/A |
| `git -C` unreadable | `git -C "$X" push` | judged by the global value | N/A |
| Free text | `gh pr merge 5 --body "fix owner/repo"` | the repo is the directory's, not `owner/repo` | N/A |
| Real repo | `gh pr merge 5 -R owner/repo`, `--repo=owner/repo`, a URL | judged by that project line, as before | N/A |
| Unknown option | `gh pr merge 5 --newflag owner/repo` | the repo is not taken from the value: the directory's line decides, as for a merge that names none | N/A |
| Function | `f() { gh pr merge 5; }; f` with a project `once` | refused, no `once` spent (counted twice) | N/A |
| `function` keyword | `function f { git push; }` | a push that may repeat | N/A |
| Plain | `gh pr merge 5` | as before, `once` spent once | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-gate-forms` (the parser: `dir`, `GATE_NODIR`, the loop depth and `again`), `tabrail-gate-words`, `tabrail-gate-resolve` (the line a repo or directory has), `settings_project_named`.
- Tests: `test/tabrail-gate-test-forms` (no tmux), `-dirs`, `-named`, `-pins` and `-deep` where a pin belongs; README's gate paragraph and its list of limits; AGENTS.md's gate bullet.

## Tasks & Acceptance

**Execution:**
- [x] The three changes, their pins (each shown failing on the old parser), README and AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row of the matrix, then the verdict and the project line it names.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-gate-test-forms`, `-dirs`, `-named`, `-pins`, `-deep`, `test/tabrail-gate-test`, `cargo test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.

## Implementation Notes

Files: `tabrail-gate-gh` (new, sourced where `tabrail-gate-forms` is: the `gh` and `glab` part, 68 lines: `gate_gh` reads whether it is a merge from every word as before and which repo it names from the words that are no option's value; `gate_gh_opt` has the option tables), `tabrail-gate-forms` (93: the unreadable directory, the function bodies, the `$(` pseudo-word; the gh block is out), `tabrail-gate-words` (48: `gate_unread`, `gate_grp`, `GATE_LOOK` with `function` and `{ }`), `tabrail-gate-resolve` (`gate_wait`: a push in GATE_NODIR or under it marks the cwd's repo as a merge does), `tabrail-gate` (the check line sources `-gh`). Tests: `test/tabrail-gate-test-gaps` (no tmux, sourced by `-forms`: 57 lines, 9 checks), `test/tabrail-gate-test-gaps-once` (a pane's once, sourced by `tabrail-gate-test`), one pin in `-wait`, one existing line of `-dirs` changed. README, AGENTS.md and CHANGELOG say it; README's list of what is not seen is changed to what is still not seen. `src/` and `tabrail.tmux` untouched (no perf run).

Readings (the spec chat's yes to 1 to 5 and the six additions, then A, B and C, 2026-12-28):
- **Unreadable directory.** A word the parse cannot work out (`$…`, a backtick, `-`, `~user`, `$(…)`: a `$(` or backtick that ends a segment appends a `$(` pseudo-word to it, so `cd $(pwd)`, which was read as `cd ~`, is unreadable too; `pushd` with none or `+N`; `git -C` with one) sends what follows to GATE_NODIR, which has no origin, so the global value judges it, and the directory the command was in is kept as one more directory to judge (`GATE_UNK`, apart from the function bodies' `GATE_ALT`: a `popd` trims the first only, a subshell's end both; counted again so a `once` is not spent; the spec chat's word, 2026-12-28): the strictest of the two decides. An empty quoted word (`cd ""`, `git -C ""`) is such a directory too. A relative `cd` after it stays under NODIR; a subshell's end and a matching `popd` give the directory back and trim the doubt they left; an absolute `cd`, `git -C /abs` and an explicit repo (`-R`) are readable again (an absolute `cd` after it leaves the old directory judged too: false refusals only). Judged results of a bad join (`$dir/$X`) are the same as NODIR's unless a directory of that very name exists, so the pins create directories named `$X`, `-`, `$(`, `+1` and a HOME that is a project's repo. One pin line of `-dirs` changes: `cd $REPO && git push` from repo-a, 0 becomes 2 (the global value is blocked); no other existing pin moved (`-forms`, `-dirs`, `-named`, `-pins`, `-deep`, `tabrail-gate-test`, `-wait`, `-git`, `-menu`, `-review`, `-slow`, `-settings`, run one at a time).
- **C (the spec chat): a refused push in an unreadable directory marks the cwd's repo** as a merge does (`gate_wait`: one condition, GATE_NODIR or a path under it; no cwd or a cwd that is no repo writes nothing); pinned for a push, a nested relative cd and a merge.
- **Free text.** Whether it is a merge is read from every word as before (an option the tables lack changes nothing: `gh --x pr merge 5`); which repo it names is read from `-R`, `--repo`, `GH_REPO=`, and the first URL or `repos/O/R` word that is no option's value (`-R` inside a group, `-dR x`, `-Rx`, `-R=x` too; a second, different name is judged as well, not replaced). The tables are from the real help (gh 2.97.0: `gh pr merge --help`, `gh api --help`; glab 1.114.0: `glab mr merge --help`; glab's `-m` takes a value, gh's is `merge`), and a flag they lack takes the next word for its value.
- **A (the spec chat): an unknown option's value does not decide alone.** A URL or `repos/…` path right after an option the tables lack, or a `-R` there, is judged as well as the directory (strictest decides, counted as two merges so no `once` is spent), and a repo named after an unknown option is always judged with the directory too. This reads the frozen sentence "a value after an option the table does not know names no repo" as "does not decide alone": **a departure from the frozen sentence, named**, because the story's other rule ("where the parser cannot tell, it refuses more, never less") collides with it on that one form. A known option's value is exact: `--body URL` names nothing and is not a second repo.
- **B (the spec chat): no special case** for `cd "$(git rev-parse --show-toplevel)"`, nor for `$PWD` or `$HOME` (they would be a second parser): README and the Check say what to do (run it in the repo's own directory, or `git -C /abs/path push`).
- **Function bodies.** `NAME() {`, `NAME ()` and `{` on the next line, `function NAME {`, `function NAME () {`, `f() ( … )` and a body that is no group (`f() if …; fi`, `while`) are tracked: a merge in one counts twice as in a loop (no `once` spent), a push in one is seen (`function f { git push; }` was not seen at all: `function` was no command word). Only a function body marks the repeat: `{ … }`, `if`, a subshell and a merge after the function stay one merge. A `cd` in a body is made where the function is called, not where it is defined: the directory a body ends in is kept (GATE_ALT) and every push and merge after it is judged there as well as where the function was defined (counted again, so no `once` is spent); a body never closed repeats to the end of the command. The `$(…)` of a quoted word is parsed with the repeat of a pending header and of `function`. `GATE_LOOK` gets `function`, `{` and `}`.
- The parse forks nothing (the hook runs before every Bash call): `test/tabrail-gate-test-gaps` traces `gate_forms` over every new form with `strace` for `clone`, `fork` and `vfork`, with a control that sees the fork of a `$(…)` (skipped where strace cannot trace).
- Old-parser evidence: the new pins fail with the old `tabrail-gate-forms` and `-words` checked out over the tree (`-forms` 9 FAIL, `tabrail-gate-test` 5 FAIL, the `-dirs` line among them); the `-wait` pin and the rest are shown by mutants.
- **Second departure from the frozen sentence**, the spec chat's decision 2: Intent 1 says an unreadable directory is judged "by the global value alone"; with a global of allowed and a project line of blocked that let `cd "$X" && git push` pass where the old parse refused it, which the story's own "where the parser cannot tell, it refuses more, never less" forbids (a missed push is the one error the gate must not make, a false refusal is allowed). So the directory the command was in is judged as well. The matrix rows hold (project allowed, global blocked: refused).
- **An empty quoted word is a word** (`GATE_EMPTY`, a placeholder in the command's words, only where the word had a quote): the old parse dropped it, and the value skip of this story made `--body` swallow the next `-R` once `""` was gone, a regression the spec chat asked to fix (`--body "" -R blocked/repo`, `-b '' URL`, `-t "" --repo=x/y` are pinned from an allowed directory); as a command word it makes no command of the next word, `env ""` and `eval ""` read past it, `cd ""` and `git -C ""` are unreadable directories.
- Frozen-text departures: the unknown-option reading and the unreadable directory, above; that is all. Known and listed in README's "Not seen": a `$(…)` in the middle of a word or before more words (`gh -R $(…) pr merge 5`, `git -C $(pwd)/sub push`: the rest lands in a command of its own), a function called from another directory than the one it was defined in, a function defined after `then`, `else` or `do` on the same line, a lone `}` line of a heredoc that ends a body early.

## Review Triage Log

Three reviewers (blind 13 findings, edge-case 11 and 3 claims, verification-gap 3 gaps and 4 others), the advisor's first pass, and three automated security reviews of the commits (5, 3 and 4 notes). Duplicates across layers are one row ("as X").

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| Advisor: "an unknown option takes the next word" must not drive whether it is a merge (`gh --x pr merge 5`, `gh api --paginate -X PUT …/merge` would be missed) | high | patch | detection (`nf`, `put`, `path`) is read from every word as before; the value-aware scan only chooses the repo; the four forms are pinned refused |
| Advisor: the matrix row for an unknown option refuses less than today where a URL follows it | high | patch (the spec chat: both) | the URL is judged as well as the directory; pinned four ways (dir allowed / repo blocked refused, dir blocked / repo allowed refused, both allowed through, a known option's text names nothing); once not spent |
| Advisor: the function body must be a real stack and the repeat flag has two sites | high | patch | `fnstk` is a frame stack (an inner group does not end the function), `again` and the quoted `$(…)` re-parse both count it; pinned with a once |
| Advisor: pushd with none or +N, and a refused push in NODIR writes no mark | medium | patch (the spec chat: C) | both unreadable; `gate_wait` falls back to the cwd for a push too; pins in `-gaps` and `-wait` |
| Advisor: wire `-gh` everywhere; tables from the help | medium | patch | `tabrail-gate`'s check line, AGENTS.md, README's Files row and tests; the versions are in the file's header |
| Advisor: show the pins failing on the old parser | medium | done | see the notes |
| Security 1, 2 / Edge / Blind: `-R` read from an option's value, `-R=x`, `-X=PUT`, `-dR x`, `-sRx`, `-iX PUT` | high | patch | the repo is named in the value-aware scan only; a short group is read letter by letter (`OPT_L`, `OPT_V`, one `=` stripped as pflag does) for `-R` and `-X`; pinned from repo-a and repo-b |
| Security: a grouped flag set that hides a value (`glab -sm`) | medium | patch | glab's `m` is a value letter; grouped letters are flags only if every one is known |
| Security: repo precedence (`URL -R other`, either order) | high | patch | the first name is the repo, a different one after it is judged as well; the same repeated is not a second |
| Security / Edge: an unknown option followed by a known value option (`--newflag --body URL`) | medium | patch | whenever an unknown option is seen the directory is judged as well as the named repo |
| Security / Edge: `f() if …; fi` (a body that is no group) and a pending header before a quoted `$(…)`, `function f { echo "$(…)"; }` | medium | patch | a compound body counts from its first word to the end of the command; the substitution re-parse counts a pending header and a `function` segment |
| Security: a function judged where it is defined, not where it is called | medium | noted | the call's directory is not followed (README, Not seen); a `cd` in the body ends with it; the pre-push hook catches a push |
| Security / Blind / Edge: an unquoted `$(…)` drops the words after it (`gh -R $(…) pr merge 5`, `git -C $(pwd)/sub push`, `gh pr merge $(cat n) -R x/y`) | medium | noted | the pseudo-word marks what comes before the `)`; the rest is a command of its own (README, Not seen); making the whole segment unreadable would change `gh pr merge $(cat n)`, which the spec chat asked to judge as before |
| Blind / VG / Advisor / Security (three rounds): an unreadable `cd` or `git -C` with a global of allowed and a project line of blocked refuses less than before | high | patch (the spec chat's decision 2) | the directory the command was in is judged as well (`GATE_UNK`, `galt` for `-C`, every readable directory before an unreadable `-C` is kept): the strictest decides, counted again so a `once` is not spent; a subshell or a `popd` that gives it back trims it; pinned for `cd`, `pushd` (none, +N), `cd -`, `cd ""`, `$(…)`, `git -C` with global allowed / project blocked, global blocked / project allowed (refused) and both allowed (through), and with a once |
| Blind / Edge: the strace check passes when strace cannot trace | medium | patch | a control `x=$(true)` must show a fork or the check is skipped with a line |
| Blind / Edge: `gate_wait` reroutes only the exact GATE_NODIR | medium | patch | the directory or a path under it; a nested relative cd and a merge pinned |
| Blind / VG: no pin for `cd ~`, `cd ~/x`, a bare `cd`, `git -C ~` (readable); `--newflag --repo X`; a lone `{` line inside a body; the `hmroot` fixture unused | medium | patch | all pinned; `~root` joins `$HOME` and `root`, so `hmroot` is the directory a wrong join would reach |
| Edge: a redirect target of `{` (`> { gh pr merge 5`) | medium | patch | the group is read only where no redirect is pending |
| Edge: `a=()` and `x=(1 2)` read as a function header | medium | patch | a header's name has no `=` or `$`; pinned with a once |
| Edge: a `cd` in a function body changes the directory after its `}` | medium | patch | a function frame keeps the directory of its `{` and `}` restores it; a plain group keeps its `cd` |
| Edge / VG: a lone `}` of a heredoc, or a case pattern's `)`, ends a body early; a header after `then`/`else`/`do` is not read | low | noted | README, Not seen: the same class as a heredoc `done` (the parse cannot tell text from a command); a miss of a `once` count, never of a refusal |
| Blind: the `forms` header and the check header are stale; tables have no provenance; names `st`, `n`, `z` collide; the dead `[+-]` of pushd; README's popd claim | low | patch | header comments edited in place (the file is at the limit, a next change splits it again); versions of gh and glab in `-gh`; helpers are `gst`, `gn`, `gz`; the pushd test is `+N`; README says a `popd` matching a `pushd` |
| Blind: common idioms are refused (`cd "$PWD"`, `$(pwd)`, `$HOME/x`) and could be resolved without a fork | low | noted (the spec chat: B) | no special case; README and the Check name the way out |
| Blind: `GATE_LOOK` widened to `{ }` and `function`; a bare `main ()` line sets a header | low | noted | only a line of a command that names push or merge is read at all; the parse forks nothing (strace pin); a stray header is a false refusal, which is allowed |
| Blind / Edge claim: an unknown option's value names no repo (frozen), a push in a function counts once | low | noted | the first is the named departure; a push's count is not used (a push's once is spent by the git side) |
| Security: `-R=` or `-X=` with nothing stuck (`gh pr -R= merge URL`) skipped the next word and lost `merge` | high | patch | the status of `gate_gh_opt` says whether the value is next (0) or stuck (1, maybe empty after one `=` is taken off); both passes use it; pinned (`-R= merge`, `-dR= merge`) |
| Security / Edge / Advisor: a function body that changed the directory (restored, or unreadable, or kept: each misses the case the others catch) | high | patch | the directory the body ends in is kept in `GATE_ALT`, the one where the function was defined stays, and every later push or merge is noted in both (`gate_note`, so the count rises and a `once` is not spent); a `cd` after it makes the old directory known again, the body's end is still judged; pinned with a global of allowed and a blocked project line, from either repo, and with a pane's once; the call itself is not followed (README, Not seen) |
| Security: `function a=b () {…}` is no header after the `=` exclusion | low | patch | the exclusion is for the one-word form only (`a=()`); pinned with a once |
| Security: a grouped option (`-dR`, `-sR`) that swallows the subcommand word (`gh pr -dR merge o/r 5`) so `merge` is missed; `env -u function gh pr merge 5` skips `gh` as a function name | high | patch | a group keeps the word after it in the detection scan (only an exact `-R` or `-X` skips its value there); the `function` keyword counts only where no wrapper is before it; pinned (`-dR merge`, `-sR merge`, `-iX merge`, `env -u function`) |
| Security: only the directory a function body ends in is kept, a relative `cd` after it moves the tracked directory only, `time function f {…}` | low | noted | README, Not seen; the call is not followed, a relative move after a body that changed the directory is judged from the tracked one |
| Security: the `)` of a `case` pattern pops a subshell or function frame | low | noted | README, Not seen (the same class as a heredoc `done`: the parse cannot tell text from a command) |
| Security / Edge: an empty quoted word is dropped by the parse, so `--body "" -R blocked/repo` is read as `--body -R blocked/repo` and the value skip swallows the `-R` | high | patch (the spec chat: a regression of this story) | `GATE_EMPTY` stands for it (only where the word had a quote); the leading-word scan, `gate_gh` (detection skips it), `eval` (strips it), `gate_gh_opt`'s value skip and the readers of `cd`, `pushd` and `git -C` (unreadable) tolerate it; pinned from repo-a, and `"" git push` is no push |
| Security (last rounds): a repeated unreadable `-C` overwrote the kept directory; a `popd` trimmed a function body's directory | medium | patch | `galt` is an array and a NODIR is never kept in it; the unreadable cd's doubt (`GATE_UNK`) is apart from a function body's (`GATE_ALT`), which only a subshell's end trims; pinned (`git -C "$X" -C "$Y" push`, `pushd …; f() { cd …; }; popd; git push`) |
| Security: a `popd` inside a subshell trims doubts older than the subshell; a relative `cd` after an unreadable one is not joined to the kept directory | low | noted | the forms header already lists a `pushd` inside a subshell as not followed; README, Not seen: false refusals only |
| Security (the last rounds on the directory stack): `popd` with an argument, in a pipeline or the background, `pushd`/`popd` inside a subshell or a function body share the one stack | low | noted | the forms header already lists `popd -n` and a `pushd` in a subshell as not followed; README, Not seen: a directory can be judged wrongly after such forms (the stack is not scoped to a subshell or a body): named, not widened, as the story says of what the parse does not follow; the pre-push hook catches a push |
| Spec chat's diff read: a later relative `git -C` or `cd` is not joined to a directory kept in `GATE_ALT`; a merge that names its repo is also noted in a function body's directory | low | noted | README, Not seen; only more refusals and a once not spent |
| Own: the `tabrail-gate-check` header did not name `-gh` | low | patch | it does |
| Own: mutants that survived or did not apply: `pass A names -R` (naming `far` in the first scan), a repeat noted as a second repo, a restored directory, a lone `{` line, a group after a redirect, `-R` in a group | medium | patch | each got its pin and is killed except `pass A names -R`, which was not equivalent: `gh pr merge 5 --body --repo org-c/repo-c` (the value of `--body`) set `far` in the first scan, so the global value decided instead of the directory: pinned and killed |

## Verification record

On the tree that is pushed (the story commit and the merge of the release tip `6683747` on `f85f6fe72ab13969e23fc1e6a4e84105721bb925`, and one commit on top of them for the spec chat's two decisions):
- One at a time, her groups file's hash `d42e44bd9c47` the same around each, all rc 0: `test/tabrail-gate-test-forms` 36 (25 before: 11 new checks in `-gaps`; `-named`, `-pins` unedited), `tabrail-gate-test` 40 (36 before: `-dirs` with its one edited line, `-deep`, the new `-gaps-once` with 4 checks), `-wait` 22 (one new pin), `-git` 26, `-menu` 22, `-review` 27, `-slow` 8, `tabrail-settings-test` 22, `tabrail-menu-test-chat` 20, `tabrail-panes-menu-test` 6, `tabrail-args-test` 11; `cargo test --offline` 655 + 7 (unchanged: no `src/`). The only existing line that moved is the `-dirs` pin named in the notes.
- The new pins fail with the old `tabrail-gate-forms` and `-words` checked out over the tree: `-forms` 9 FAIL (the unreadable directory, what is judged as before, the free text, the tables, the two names, the function bodies, the empty word, the strictest of both, a body that changes the directory), `tabrail-gate-test` 5 FAIL (the `-dirs` line, the function bodies with a once, the URL after an option the tables lack, a body that changes the directory, an unreadable directory with a once). The `-wait` pin and the rest are shown by mutants.
- Mutants of every rule on the real files, 94, each through the test that owns the pin (the file restored by `git checkout --`): 92 killed by real FAILs, two equivalent (a doubt noted twice when the directory is already unreadable, an unreadable `-C` kept as a directory when it is NODIR: both only raise a count that is already over one), and one more, earlier, equivalent (a swallowed repo noted once instead of twice). Many survived at first and got their pin: the grouped option letters, every flag of the tables one by one, a bad join that reaches a real directory (the pins make directories named `$X`, `-`, `$(`, `+1` and a HOME that is a repo), a lone `{` line, a group after a redirect, a repeated name, a function body's `cd` and its count, `--body --repo X`, the empty word (dropped, read as a command, kept by `eval`), the subshell and `popd` trims, the `-C` directories. They cover the unreadable words and the pseudo-word, `pushd`, `git -C`, the function header, the keyword and a wrapper before it, a body without a group, the frame stack and its repeat in both places, the directories a body leaves and the doubt of an unreadable cd (noted, counted, trimmed), every long and short option of the tables and the glab `-m`, the swallow of an unknown option and of a `-R` after it, the first and the second name, the directory judged with an unknown option, `-R=`, `-X=` and grouped letters, `GATE_LOOK` and `gate_wait`.
- Probes (tmux 3.8, gh 2.97.0, glab 1.114.0, read-only help text only): the tables of `gate_gh_opt` are from `gh pr merge --help`, `gh api --help` and `glab mr merge --help`; no test runs `gh` or `glab` (tests stub them); `strace` shows the parse forks nothing over every new form (control: `x=$(true)` shows the fork); bash drops `\001` from some expansions (`${seg[*]:i+1}`), so the empty word is `\002`.
- Scrub of the added lines and the PR text against the real-name files and the pattern list: nothing; frozen block `04fd6ece8aa1` untouched; every file of code or test is under 100 lines (`tabrail-gate-forms` 91, `tabrail-gate-gh` 68, `tabrail-gate-resolve` 78, `tabrail-gate-words` 63); `src/` and `tabrail.tmux` untouched (no perf run).
- Not run by me: a real Claude chat under the hook with these forms, the real `gh` and `glab` (a merge), lazygit, a tmux other than 3.8.
