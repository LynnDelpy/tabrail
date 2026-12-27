---
title: 'Parser gaps: an unreadable cd, a free-text option value, a function body'
type: 'feature'
created: '2026-12-27'
status: 'ready-for-dev'
baseline_commit: '092a9e1'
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
- [ ] The three changes, their pins (each shown failing on the old parser), README and AGENTS.md, CHANGELOG with the `Check:` bullet.

**Acceptance Criteria:**
- Given each row of the matrix, then the verdict and the project line it names.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `test/tabrail-gate-test-forms`, `-dirs`, `-named`, `-pins`, `-deep`, `test/tabrail-gate-test`, `cargo test` -- expected: no FAIL, her groups hash unchanged around each, one tmux test at a time.
