---
title: 'The menu like before: lines, no headings, nothing greyed'
type: 'fix'
created: '2026-12-31'
status: 'ready-for-dev'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-tabrail-menu/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-chat-gate/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Lynn, 2026-12-31, with a screenshot of the Ctrl+Space menu: "now that looks pretty bad?" tmux draws a greyed item with the dim attribute only, and her terminal shows no dim: the headings and the dead entries look like live ones. No line separates the sections, the menu has 37 rows, and her own tools moved to the bottom.

**Approach:** the menu reads like the one it replaced: groups with a line between, no headings, nothing greyed, her tools first. An entry that cannot work is not there.

**Groups, in this order, one separator between two groups that have entries:**

1. the entries of the file `@tabrail_menu_extra` names, as written, with no heading;
2. `w`, `Tab`, `d`, `s`, and `n`, `z` only where the pane's window is the dashboard (`@dash`);
3. `c`, `m`, `x`, `v`, `b`, `k`, `p`;
4. the chat's, only where the tab has a Claude and the chat menu is on: `push: VALUE (FROM)` (`1`) and `merge: VALUE (FROM)` (`2`) with the gate on; `review (N)` (`review` for a merge's mark, `3`) only with the gate on, something waiting, the `review` row on and lazygit on PATH; `tell me when it is done: on|off` (`4`);
5. `y`, `i`, `?`, `r`;
6. `send Ctrl+Space`.

`u` (restart the sidebars) is gone: `r` restarts them. The other entries keep their names, letters and commands; the chat's names are lower case, as the rest.

## Boundaries & Constraints

**Always:**
- No leading, trailing or double separator, with no Tools file, a rejected one, or any part of group 4 missing.
- A Tools entry whose letter tabrail also uses now wins (tmux takes the first): the file is the user's, and this is decided, not an accident.
- A window too short: all separators go first, then the done switch, then the note as today.
- Two tmux calls (three where tmux rejects the Tools file). `#{@dash}` joins the existing `display -p`, before `@tabrail_menu_extra`, whose path is everything after it.
- Files under 100 lines; README, `tabrail-keys.list` (and README's table of it), CHANGELOG with a `Check:` bullet; synthetic names; throwaway servers, one test at a time, her groups hash around each.

**Never:** a heading; a name that starts with `-`; anything that needs dim to be read; a change under `src/`; reading or parsing her Tools lines beyond what is done today.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Claude tab | gate on, nothing waits | groups 1 to 6; group 4 is `1`, `2`, `4` | N/A |
| Commits wait | `@gate_wait` `2;REPO` | group 4 has `review (2)` | N/A |
| Shell tab | no Claude | no group 4, one separator between 3 and 5 | N/A |
| Dashboard tab | `@dash` set | `n` and `z` after `d` and `s` | N/A |
| Gate off | settings page | group 4 is `4` alone | N/A |
| Chat menu off | settings page | no group 4 | N/A |
| No Tools file | option unset or file gone | the menu starts with group 2, no separator above | N/A |
| Rejected Tools file | a line tmux cannot read | the menu without group 1, the message as today | N/A |
| Letter twice | a Tools entry `c` | the key runs the file's entry | N/A |
| Short window | 24 rows | no separators, then no done switch, then the note | N/A |

</frozen-after-approval>

## Code Map

- `tabrail-menu` (`part`, `build`, `fit`, the `display -p`), `tabrail-menu-items` (the sections' text, `S_END`), `tabrail-menu-chat` (`chat_why`, `chat_section`, `chat_done`), `tabrail-keys.list` (`menu` rows: `u` gone, the "greyed" wording).
- Tests: `test/tabrail-menu-test` (+ `-size`, `-more`, `-panes`, `-24`), `test/tabrail-menu-test-chat` (+ `-git`, `-more`), `test/tabrail-keys-test`. The `tools-dup` case of `-more` pins the old rule and flips. The `-24` fixture changes: regenerate it on purpose and read its diff.

## Tasks & Acceptance

**Execution:**
- [ ] The change, tests, README, keys list, CHANGELOG under `## 2026-12-31`.

**Acceptance Criteria:**
- Given the real `tabrail-menu` on a throwaway server shown in an outer one, 233x92, with `menu-style bg=#1e1e2e,fg=#cdd6f4`, `menu-selected-style bg=#313244,fg=#b4befe,bold`, `menu-border-style fg=#6c7086`, `menu-border-lines rounded`: when captured with `capture-pane -p -e` on a Claude tab, a shell tab and the dashboard tab, then no row carries the dim attribute, the separators are as above, and every letter of the old menu is there where it did something. Put the three plain captures into the PR body and look at them yourself.
- Given each matrix row, then a test.

## Verification

**Commands:**
- the menu, chat and keys tests, `test/tabrail-panes-test`, `test/tabrail-panes-menu-test` -- expected: no FAIL, her groups hash unchanged around each.

## Implementation Notes
