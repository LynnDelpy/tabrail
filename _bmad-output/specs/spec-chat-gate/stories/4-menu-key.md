---
title: "The chat's menu and key"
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

**Problem:** the values exist (story 2) but only a shell sets them (SPEC CAP-5).

**Approach:** the right-click menu of a tab whose pane runs Claude (`Tab.claude_any`) gets entries for `Push` and `Merge`: blocked, once, allowed and `default` (the chat has no value of its own: the project's line or the file's value decides; marked where the pane has no option), the chat's current one marked, below a separator and after the existing entries (their order unchanged). An entry runs `tabrail-gate set KIND VALUE PANE` with the chat's pane (story 2 wrote `set` for three values: this story adds `unset`, which unsets the pane option, the way back from a merge's once that left `blocked` behind): the only one that runs claude, else `Tab::jump_pane()` (a split tab with two Claudes: the winner as `tabrail-jump` picks it); a tab with no Claude has no entry; the `Chat menu` row off (story 1) has none. The menu text carries the current values, so the sidebar reads the chat's `@gate_push` and `@gate_merge` through the frame's one `list-panes` ask (two more fields, kept on the `Tab` for that pane) and rewrites the row's menu file when they change. A root key (never prefix) opens a small chooser popup in the style of `tabrail-pick` for the current tab's chat with the same six choices.

## Boundaries & Constraints

**Always:**
- Names go through `menu::clean`; the entries are tmux `{ }` blocks as the others; the menu files stay one per screen row (`menu.rs write`), so a scrolled list needs no offset.
- A tab with no Claude draws and menus byte for byte as before (the pinned menu tests); the new entries add no tmux call per redraw.
- The value is set on the pane, then `sidebar-refresh`; the next hook call reads it.
- Files under 100 lines (`menu.rs` is 95: the entries are a sibling file, `menu/chat.rs`); unit tests beside the module; `test/tabrail-gate-test-menu` with a real right click through the outer server and the menu file; README, AGENTS.md (fields, the key), CHANGELOG with a `Check:` bullet. Synthetic names.

**Never:** an entry on a group or empty-space menu; a prefix binding; touching a pane of another tab.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Claude tab | right click on its row | the menu has the eight entries, the current ones marked | N/A |
| No Claude | a shell tab | the menu as before | N/A |
| Choose | `Push allowed` | the pane's `@gate_push` is `allowed`, the menu file marks it, the next hook call allows | N/A |
| Split | two Claudes | the entry acts on `Tab::jump_pane`, the other chat is untouched | N/A |
| Menu off | `Chat menu` off in the file | no entries | N/A |
| Key | the root key on a Claude tab | the chooser, the same eight | no Claude: a message, nothing set |
| Restart | tmux server restarted | the values are gone, the menu marks `default` and shows what it resolves to | N/A |
| Scrolled | the list scrolled by 10 | the menu is the row on screen's | N/A |

</frozen-after-approval>

## Code Map

- `src/menu.rs` and `src/menu/group.rs` (`for_row`, `Place`, `Files::write`, `clean`), `src/model.rs` and `src/model/tab.rs` (`FIELDS`, `Tab::jump_pane`, `record_pane`), `src/frame.rs` (`HEAD`, the field-count assert), `tabrail-pick`, `tabrail-jump` (the winner), `tabrail-keys.tmux`, `tabrail-mouse.tmux`.
- Tests: `src/menu/tests`, `src/model/tests`, `test/tabrail-gate-test-menu`, `test/tabrail-reader-test` (a real right click).

## Tasks & Acceptance

**Execution:**
- [ ] The two fields on `Tab`, `menu/chat.rs`, the key and its chooser, tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (right-click a Claude tab, choose `Push allowed`, `tmux show -pv -t PANE @gate_push`).

- [ ] Test pins that story 3's mutants left open (tests only, in `test/tabrail-gate-test-git` or its siblings; no code of story 3 changes): `CLAUDECODE=0` and `CLAUDECODE=true` are not gated (only exactly `1` is); a repo hook file that is not executable is ignored as git ignores it (a commit under the env passes, no exec error from the dispatcher); `tabrail-gate setup` refuses, with one stderr line, where `tabrail-gate-hooks/hook` is not executable.

**Acceptance Criteria:**
- Given each row, then the menu file's text and the pane's option.
- Given a real right click through the outer server, then tmux's menu shows the entries.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`, `test/tabrail-gate-test-menu`, `test/tabrail-reader-test`, `test/tabrail-split-test`, `test/tabrail-perf-test 5 75` (ABBA) -- expected: no FAIL, no regression, her groups hash unchanged around each, one tmux test at a time.
