---
title: 'The list file and the add command'
type: 'feature'
created: '2026-12-04'
status: 'done'
route: 'dispatch'
review_loop_iteration: 0
baseline_commit: '3cccb4bf04d8f13020649e0ee06d8438d64eb548'
context:
  - '{project-root}/_bmad-output/specs/spec-todo-list/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-todo-list/todo-file.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Agents notice things outside their task and the finding dies with the session; there is no shared list to drop it into.

**Approach:** One command, `tabrail-todo`, reads and writes the list file (todo-file.md): agents `add` low, tagged items with an optional detail, deduplicated and capped per session; Lynn's side (`add` as `me`, level, edit, done, delete, list) is there for the corner (stories 2, 3) and the shell. `~/.claude/CLAUDE.md` tells every session to add what it finds outside its task, unasked, after reading the list.

## Boundaries & Constraints

**Always:** Agent adds (`CLAUDE_CODE_SESSION_ID` set, no `me` flag) are low and carry the session id and folder as origin; at most 3 per session id; a duplicate (todo-file.md) is refused with a message naming the existing item; refusals exit non-zero with one line on stderr. Tag: `tabrail-tmux group DIR` unless it says Default, else the git top-level's name, else the folder's name. Every write: lock, write beside, rename into place, through a symlink, mode kept; an unparseable line is kept byte for byte. Done appends the item with its done time to `todo.done`; delete leaves no trace. An item is addressed so that a concurrent add or hand edit never makes an action hit another item.

**Never:** Agents editing, re-levelling, finishing or deleting (the CLAUDE.md text says so); the list in git; network calls; a crate.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Agent add | session S in `~/Dev/tabrail`: add "drag test flaky" detail "fails 1 in 5" | low item, tag tabrail, origin S + folder, added time | N/A |
| Duplicate | add "Drag  test FLAKY " while that item is open | refused, names the open item | exit 1, nothing written |
| Done duplicate | same text, the old item done | added | N/A |
| Cap | 4th add from S | refused, names the limit | exit 1 |
| Me | `add --me "renew harbor token"` in a shell | normal item, origin me, no cap | N/A |
| Tag fallback | folder in no group, inside a git repo `x` | tag `x` | N/A |
| Concurrent | 10 adds at once from 10 sessions | 10 items | none lost |
| Hand line | a line Lynn typed without the full form | listed as normal with its whole text; unchanged by later writes | N/A |
| Level/edit/done/delete | on an item | changed as asked; done to todo.done | unknown item: exit 1 |
| Symlink | list file is a symlink, mode 600 | still a link, mode 600 | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-tmux:9,24` -- `group DIR`: a folder's group by the longest folder, Default when none.
- `tabrail-groups-move` -- the safe-write pattern (`readlink -f`, write `.new.$$`, `chmod --reference`, `mv`).
- `~/.claude/CLAUDE.md` -- Lynn's global agent instructions (plain file, not in vmConfig): gains a short "Todo list" section.
- `README.md` -- a "Todo list" bullet and the command's usage; `tabrail-test-lib` -- harness pattern for a test script.

## Tasks & Acceptance

**Execution:**
- [x] `tabrail-todo` (+ a sourced file if it passes 100 lines) -- add, list, level, edit, done, delete; list path from `@tabrail_todo`, else `~/.local/state/tabrail/todo` -- CAP-4, CAP-6
- [x] `tabrail-todo-test` -- the matrix on a temp list file
- [x] `~/.claude/CLAUDE.md` -- when you notice something outside your task worth doing later, read `tabrail-todo list`, and if nothing says the same, `tabrail-todo add "…" --detail "…"`; never change or remove items -- CAP-4
      (appended with Lynn's go-ahead; that file is outside this repo)
- [x] `README.md`, `AGENTS.md` -- the command, the file, `@tabrail_todo`

**Acceptance Criteria:**
- Given the list file absent, when the first add runs, then the folder and file are created.
- Given `tabrail-todo list`, then it prints open items by level, then age, each with level, text, tag.

## Verification

**Commands:**
- `bash -n tabrail-todo && wc -l tabrail-todo*` -- expected: ok, every file under 100
- `./tabrail-todo-test` -- expected: every line `ok`

## Review Triage Log

Layers: BH blind-hunter (13), VG verification-gap (8 pre-verified) + VGO its other findings (4),
EC edge-case-hunter (13), SEC the host's commit security review (1). No intent_gap and no bad_spec,
so no loopback; `review_loop_iteration` stays 0.

| # | Finding | Verdict | Route | Evidence |
|---|---|---|---|---|
| SEC1 | `clean()` strips only tab and newline, so ESC and other control bytes reach the file and every corner | medium | patch | Agent text is the vector and stories 2-3 render the list in a borderless pane in every tab, so one poisoned item corrupts the whole screen. Does not conflict with the hand-line matrix row, which is about not rewriting the file, not about raw output |
| BH3 + EC9 | No readability guard; `list` exits 0 on an unreadable list, and the cap's awk read fails into an empty `n` that voids the cap | high | patch | Verified: `list` on a chmod-000 list exits 0, prints nothing, leaks `awk: fatal: ... Permission denied`. With the CLAUDE.md block now live every session reads that as an empty list and re-adds everything. `tabrail-timer:23` has the guard this script lacks |
| BH1 | A fresh `.done` inherits no mode | medium | patch | Verified: list at 600 yields `todo.done` at 644 under umask 022, because `put` skips `chmod --reference` when the target is absent. todo-file.md requires the mode kept on every write |
| BH13b | `list`'s `%-10s` tag field pads but never truncates | medium | patch | Verified: a 24-char tag shifts the text column. Story 2 parses the corner by column and `tabrail-todo-test:22` asserts exact column strings |
| BH7 | The test rebuilds the harness and hardcodes `-L tabrail-todo` instead of `L=todo; source tabrail-test-lib` | medium | patch | Verified: the lib provides `sock()`, `check()`, `R`, `T`, `fails`, `cleanup`, all duplicated by hand; `tabrail-folder-test:9` and `tabrail-jump-test:11` are the pattern. Two concurrent runs share one server and `cleanup` kills the other's. The story's own Code Map names the lib |
| VG1 | The cap counts done items, but no test ever finishes a session item | medium | patch | Pre-verified: the awk prints 3 with the done file and 2 without, and the suite still passes either way |
| VG2 | Concurrent adds from one session are never tested, so the cap's read-under-lock ordering is unverified | medium | patch | Pre-verified: the 10-way burst uses 10 distinct sids, so every process legitimately sees 0 and the ordering is unobservable |
| VG3 | No write is ever exercised without a reachable tmux server; only `list` is | medium | patch | Pre-verified: dropping the trailing `true` makes a successful add exit non-zero with a stderr line, which the contract defines as a refusal; the agent retries and is refused as a duplicate |
| VG4 + BH8 | `--tag` is documented and parsed but never exercised with a value | medium | patch | Pre-verified: the only `--tag` in the suite is in the usage table with its value missing; making the flag a no-op passes the whole suite |
| VG5 | Nothing exercises `clean()`'s tab/newline folding | medium | patch | Pre-verified: dropping the `tr` splits one add into a bogus hand item that `level`/`edit` then refuse to repair; the suite stays green. Same function as SEC1 |
| VG6 | `~` expansion in the list path is untested, though the repo tests the same concern elsewhere | medium | patch | Pre-verified: deleting the expansion makes `mkdir -p` create a literal `./~/x` per working directory. `tabrail-folder-test:25` tests exactly this for group folders |
| VG7 | The hand-line refusal is asserted by exit status alone, which the unknown-item path shares | low | patch | Pre-verified: the message can be lost or collapse into "no such item" and `$u == "1 1 "` still holds |
| VG8 | Emptying the list is never exercised | medium | patch | Pre-verified: the list never falls below six lines, so a plausible "don't write an empty file" guard would make `done`/`delete` of the last item a silent no-op while still appending to `.done` |
| BH12 | Nothing checks the `sidebar-refresh` buffer | medium | patch | `save` sets it with errors swallowed and it is the signal stories 2-3 redraw on; the test owns a tmux server, so one `show-buffer` pins it down |
| BH2 + EC3 | `mkdir -p` and the lock run on every invocation, `list` and usage errors included | low | patch | Verified: `list` and a bare typo both create the state folder; `done nope` leaves `todo.lock` beside a list that does not exist. The AC ties folder creation to the first add and `tabrail-timer-state-test:18` asserts `! -e $T/state` |
| EC1 | `dir=${PWD//$'\t'/ }` folds tabs but not newlines, while `clean` folds both | low | patch | A newline in `$PWD` splits the record; the fix is a direct correction to `$(clean "$PWD")` |
| EC5 | `flock` has no timeout, so a stalled holder blocks every later add forever with no message | low | patch | Plausible on a full disk, and the fix is one flag plus a message |
| BH10 + EC13 + VGO3 | README overstates hand-edit safety, and its `.done` wording does not match `DONE` being derived from the symlink target | low | patch | `flock` serializes only this command's writers, so an editor saving between read and rename is overwritten; verified that `.done` lands beside the link target, not beside the configured name |
| BH11b | README Setup has no step for the CLAUDE.md block | low | patch | The `ln -s` line is there but the text to paste is not, so a fresh install wires up no agent behaviour |
| BH13a | `AGENTS.md:34` runs ~140 chars against the file's ~110 wrap | low | patch | The rest of the diff wraps correctly |
| VGO2 | The test's "else the folder's (work)" clause asserts a hardcoded fixture tag | low | patch | The clause passes regardless of `project()`; the fallback is genuinely covered at `:38`, so the label overstates the check |
| EC11 | A text beginning with two dashes cannot be added | low | rejected | `--*)` catches it before the text branch. Unlikely in everyday agent prose and the fix adds a branch |
| EC2 | `@tabrail_todo` with no slash makes a directory of the list's own name | low | rejected | Verified that `${FILE%/*}` is the filename itself, but README documents absolute paths and the fix adds a guard |
| BH5a + EC8 | `edit` can create the duplicate `add` refuses | low | rejected | Real: `change()` runs no fold pass. Lynn's own deliberate edit, visible in `list`, and the fix adds a second awk pass |
| BH6 | A hand-typed line can never be levelled or corrected through the command | false | rejected | todo-file.md's "never rewritten unless Lynn edits that item" permits the rewrite, it does not require the command to offer it, and README documents the real behaviour. The alternative fix is to edit this build's spec |
| BH9 + VG-note | The cap counts live items, not adds, so a delete re-earns a slot | low | rejected | Real and deliberately commented, but it needs Lynn deleting an agent's item while that session still runs, and recording the spend would add persistent per-session state |
| EC4 | `newid` can write an empty id if `od` or `/dev/urandom` fails | low | rejected | On a non-empty list the grep guard catches it and `die`s; needs a urandom failure, and the fix adds a guard |
| EC6 | Orphan `.new.$$` left on SIGINT or SIGTERM | low | rejected | `put` already cleans the ordinary failure path; signals are rare and the fix adds a trap |
| EC7 | `finish()` appends to `.done` before `remove` succeeds, so an item can be open and done at once | false | rejected | The window is real but the proposed fix is worse: removing first trades a recoverable duplicate for outright data loss if the append then fails. Today's order never loses an item, which is the correct trade |
| EC12 | `--me` from a session bypasses level and cap | false | rejected | The frozen Boundaries define an agent add as `CLAUDE_CODE_SESSION_ID` set *and no `me` flag*, and the matrix defines `--me` as the human path. Specified behaviour, advisory by design |
| BH5b | `detail` is write-only: no command shows or edits it | false | rejected | Showing a detail is CAP-5, which story 3 owns. Excluded by the intent itself, not merely by this story's plan |
| BH11a + VGO1 | README documents a CLAUDE.md instruction that does not exist | false | rejected | Stale at diff time only: the block was appended to `~/.claude/CLAUDE.md` with Lynn's explicit go-ahead during this run, so README now matches reality |
| BH-note | The story's Verification only syntax-checks `tabrail-todo`, not the two sourced files | low | rejected | The fix is to edit this build's spec. Ran `bash -n` on all four files myself instead: clean |
| EC10 | An adder in `/` stores an empty tag | low | rejected | `${top##*/}` of `/` is empty. Nobody files a todo from `/`, and the fix adds a fallback |
| BH4 + EC-adj | `@tabrail_todo` set but no reachable tmux server falls back to the default path, giving a second invisible list | maybe-false, medium if true | defer | Needs the option set *and* the adder outside tmux. The option is optional and unset by default, and I could not establish which holds in Lynn's config. What would settle it: whether `@tabrail_todo` is set in her `~/.tmux.conf` and whether agent shells ever run outside a tmux pane |

