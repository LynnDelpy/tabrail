---
title: 'The agents panel'
type: 'feature'
created: '2026-12-16'
status: 'ready-for-dev'
route: 'dispatch'
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/_bmad-output/specs/spec-claude-stale-state/SPEC.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** Which agents wait for Lynn means reading the sidebar's rows tab by tab (SPEC CAP-2, CAP-6).

**Approach:** The dashboard's agents pane runs a mode of the `tabrail` binary that lists every Claude Code tab of the session: the sidebar's own state text, then group and topic, in Alt+0's order (waiting longest, done or failed oldest first) then working, then idle. A click or `Enter` on the selected row goes to the tab; `j`/`k` and the arrows move the selection, marked `❯`. It draws only while the page is shown.

## Boundaries & Constraints

**Always:**
- The state text comes from `status::status` with the record correction, so one tab never reads differently here and in the sidebar; no `@claude*` option written, no hook added.
- Only tabs whose content pane runs `claude`; background agents appear as the sidebar shows them (`⧉ agents`), not as rows.
- Hidden page: nothing drawn, no tick (shown.rs). Changed lines only (AGENTS.md draw rule). A change shows within 1 s. The selection stays on the same tab while rows reorder.
- Keys: the pane asks for no mouse it does not use, runs `stty -ixon icrnl` and reads whole escape sequences (AGENTS.md); it learns it holds the keyboard from story 1's documented key and marks `❯` only then.
- No tmux control client of its own: it dials the session's hub (`Tmux::attach`, link.rs, hub.rs) as a sidebar does, tells it shown or hidden, so `ctl` stays at one per session.
- It never sets `@sidebar` on its pane (main.rs does for a sidebar) and starts no sleep child named as the binary (main.rs does, so resurrect restores a sidebar from it): `restart` would respawn the panel as a sidebar, `reap` and `model::tabs` would stop counting it as an own pane, and a restore would make it a second sidebar.
- Files under 100 lines, standard library only; `FIELDS` grows at its end (`@claude_waits`).

**Never:** a menu, typing into a tab, a count in the sidebar; testing on the default socket.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Order | claudes: waiting 5 min, waiting 2 min, done, working | rows in that order | no `@claude_waits`: last of its tier |
| Same text | any tab | equals that tab's sidebar status | N/A |
| Change | state written, claude exits | shown within 1 s, row gone | N/A |
| Click | row | `select-window` to its tab | tab gone: nothing |
| Keys | `j`, `k`, arrows, `Enter` with the keyboard in the pane | `❯` moves, stops at both ends; `Enter` shows that tab | tab gone: nothing |
| No keyboard | pane without it | no `❯` | N/A |
| Blank click | below the rows | nothing | N/A |
| No claude | none runs | one dim line saying so | N/A |
| Hidden | page not shown | no draw, no tick | N/A |

</frozen-after-approval>

## Code Map

- `src/model.rs` -- `FIELDS` (25), `tabs()` content pane rule; `src/status.rs` -- `status(tab, now)`; `src/record.rs`, `src/frame.rs` -- the record attached to each tab.
- `src/main.rs` (82), `src/turn.rs` (98), `src/draw.rs`, `src/shown.rs` (94) -- the sidebar's loop: mode switch (`--hub` is one already), turn, changed-lines drawing, shown/hidden.
- `src/control.rs` (86), `src/link.rs`, `src/link/dial.rs`, `src/hub.rs`, `src/route.rs` -- the connection through the session's hub (spec-memory story 6): what a panel dials and what a hidden view is sent.
- `src/input.rs` -- clicks only today; a key reader joins it (`stty`, whole escape sequences).
- `tabrail-jump` -- the order Alt+0 uses (`@claude_waits`, tiers). `tabrail-corner-keys` -- how a pane marks its selection and reads keys.
- `test/tabrail-claude-test` -- stand-in claude (`exec -a claude sleep 1d`, `default-shell /bin/bash`), `@claude` set by hand; `test/tabrail-jump-test`; `test/tabrail-test-lib`.

## Tasks & Acceptance

**Execution:**
- [ ] new `src/agents*.rs` -- rows, order, draw, click, keys; a mode of the binary the agents pane runs.
- [ ] `src/model.rs`, `src/main.rs`, `src/input.rs` -- `@claude_waits` at the end of `FIELDS`; the mode switch; the key reader.
- [ ] `tabrail-dash` (story 1) -- the agents pane starts the mode.
- [ ] `test/tabrail-dash-agents-test` (new) -- the matrix rows, clicks and keys; unit tests for the order.
- [ ] `README.md`, `CHANGELOG.md` -- the dashboard bullet, the keys, Files rows, one line.

**Acceptance Criteria:**
- Given four stand-in claudes (waiting 5 min, waiting 2 min, done, working), then the panel lists them in that order and each state text equals its sidebar status.
- Given a state change or an exited claude, then the panel shows it within 1 s; a click on a row shows that tab.
- Given the keyboard in the panel and no mouse event, then `j` and `k` move `❯` and `Enter` shows the selected row's tab.
- Given the panel running, then the session still has one tabrail control client, and the panel's pane has no `@sidebar`; after a resurrect restore the dashboard has exactly one sidebar.
- Given three runs of `tabrail-perf-test 5 75` with the page hidden, then each figure is within noise of three runs on the release branch before this story (state both; limits that `main` already misses, the hook's 10 ms and the 1.5x switch ratio, stay as they were: spec-memory story 8's) and `ctl` stays at most one per session.

## Design Notes

From story 1 (tabrail-dash-panel, TOLD in tabrail-dash): a panel is told it holds the keyboard by `ESC [ I` and
that it lost it by `ESC [ O`, read whole as a pair. It is told on every change of the active pane, not on a tab
enter or leave, and a panel that did not move gets `ESC [ O` again: treat both as a state to set, never as an
event to count. The placeholder panel names itself and shows `❯` while it holds the keyboard; the agents panel
replaces it. btop (story 3) is the one panel kept out of TOLD.

## Verification

**Commands:**
- `cargo build --release --offline` and `cargo test --offline` -- expected: no warnings, pass.
- `./test/tabrail-dash-agents-test`, `tabrail-claude-test`, `tabrail-jump-test`, `tabrail-shown-test`, one at a time, then `./test/tabrail-perf-test 5 75` -- expected: no FAIL.
