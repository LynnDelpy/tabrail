---
title: 'The agents panel'
type: 'feature'
created: '2026-12-16'
status: 'in-review'
baseline_commit: 45d6521af48de8e2c1162848cc294353f9153896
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
- [x] new `src/agents*.rs` -- rows, order, draw, click, keys; a mode of the binary the agents pane runs.
- [x] `src/model.rs`, `src/main.rs`, `src/input.rs` -- `@claude_waits` at the end of `FIELDS`; the mode switch; the key reader.
- [x] `tabrail-dash` (story 1) -- the agents pane starts the mode.
- [x] `test/tabrail-dash-agents-test` (new) -- the matrix rows, clicks and keys; unit tests for the order.
- [x] `README.md`, `CHANGELOG.md` -- the dashboard bullet, the keys, Files rows, one line.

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

## Implementation Notes

- **Process:** implemented inline, not through the step-03 subagent, so the patch round below is applied by the same session. The three
  reviewers were read-only subagents: none ran a test, and tests ran one at a time with the groups file hashed around each.
- **Mode:** `tabrail --agents` (`main.rs`, before it reads `TMUX_PANE`; `src/agents.rs`, `agents/rows.rs` rows and order, `agents/select.rs`
  selection, keys and clicks). It dials its session's hub through `Tmux::attach` and tells it shown or hidden (`shown.rs`), so `ctl` stays at one;
  it sets no `@sidebar` and starts no sleep. `model::list` is the one `list-panes` command of the sidebar and the panel; `FIELDS` grows
  `@claude_waits` at its end.
- **Keys:** `input/keys.rs` reads keys and the mouse from one stream (`click` is factored out of `read_clicks`, unchanged): `j`, `k`, arrows, Enter,
  the wheel as a step, ESC [ I and ESC [ O, whole; an Alt+key or any other sequence is dropped whole, a lone Esc after 50 ms. The pane asks
  for `?1000h ?1006h` only (no motion), runs `stty -icanon -echo -isig -ixon icrnl`, no wrapping, the alternate screen (no history).
- **Order:** tiers by what the row reads (`status::status` kind, the session record's correction included, so a row sits where it reads):
  wait, done and fail, busy, dim; in a tier by `@claude_waits` (none last), then window index. Alt+0 (bash) goes by the raw `@claude`, so the two
  differ for a tab whose record corrects it (`⧉ agents`, `◇`): the panel is "Alt+0's order" everywhere else, and the test walks Alt+0 over the first
  four rows. Working and idle rows are ordered by `@claude_waits` too (the matrix says "last of its tier"); a stale value there is only an order.
- **Tick:** shown, the panel asks tmux twice a second (`display` for its size, one session-wide `list-panes`) and reads the records, where a
  sidebar does it once a second: no notification fires when a window option changes, and "within 1 s" needs it. Hidden it does nothing (test: no
  draw, no context switch in 3 s); a click or Enter that switches tab draws one more frame, as a sidebar's click does.
- **Selection:** kept by window id; a tab gone leaves it on the same row index, kept in range, and Enter acts on the row drawn. A tab killed in the same
  instant as Enter is answered by tmux's error (`%error` ends a reply, `hub/out.rs`) and nothing happens, or, if the redraw came first, the
  neighbour row now marked is shown: the test accepts both.
- **Dashboard row:** the panel is the dashboard's active pane, so the sidebar read `dashboard · tabrail` while it held the keyboard;
  `program::mark` leaves `tabrail` unmarked.
- **tabrail-dash:** `prog agents` is the binary with `--agents` only if it is newer than `src/agents.rs`; a binary built before this story (pulled,
  not built) would run in the pane as a second sidebar, so the placeholder runs until the build. `restart` and `load` use `prog`, so both renew it.
- **Perf:** `tabrail-perf-test` takes `DASH=1` (the dashboard opened first, its page left hidden, `panel=` its agents panel's PSS, which `pss` leaves
  out as a tab's own pane). Figures in the PR.
- **Left:** a dead panel is not respawned (a panel exiting leaves a smaller dashboard, as the placeholders did; `tabrail-tmux restart` renews the
  ones that live); Page keys, Home and End; characters are counted, not columns, as in the sidebar.

## Review Triage Log

Three layers (blind, edge-case, verification-gap) and the plugin security review, 38 findings, grouped by root cause; "patch" is done in this branch.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| dashboard's sidebar row reads `· tabrail` while the panel is active | medium | patch | `program::mark` skips `tabrail`; checked in the test |
| an older binary (pulled, not built) in the pane runs as a second sidebar | high | patch | `prog` needs the binary newer than `src/agents.rs`, else the placeholder; edge test with a copy of the scripts |
| record correction wired in `agents.rs` but no test sees it | medium | patch | a session record on a waiting stand-in: same text as the sidebar, in the busy tier |
| scrolling and the click offset (`top`) unverified | medium | patch | `row_at` and `follow` pure with unit tests; a three-line panel with four rows, `j` and a click on line 2 |
| `tabrail-tmux restart` renewing the panel only checked by pid | medium | patch | edge test: start command, no `@sidebar`, one sidebar after the restart |
| a right click never sent | low | patch | test: a right press changes nothing |
| wheel dropped while mouse reporting is on | low | patch | the wheel is a step (`keys.rs`, unit test) |
| `WAITS` and index 17 not pinned to `FIELDS` | low | patch | unit test |
| restore checks pass when the panel is missing (`-z` of an empty pid) | low | patch | `-n` added to both |
| README "asks nothing", "Alt+0's order" overclaimed | low | patch (doc) | "ticks nothing", the record tiering named, the tick named |
| README row of `tabrail-perf-test` lacks `DASH` | low | patch (doc) | added |
| Enter after the selected tab is gone opens the neighbour | false | none | Enter acts on the row drawn; a stale frame gets tmux's error and nothing happens (tested both ways) |
| key thread ends on a read error or EOF | false | none | same loop as `read_clicks`; no signal handler, so no EINTR; EOF is the pane gone |
| startup `tmux display` failing leaves the alternate screen on | low | rejected | the process exits and the pane closes; the sidebar does the same; the fix adds a branch for no reachable case |
| wake and "shown" guard as in `turn.rs`; Enter draws one more frame while hidden | low | rejected | a panel clicked is a panel shown; one extra frame is the sidebar's own click behaviour |
| `@claude_waits` `+5` parsed by Rust, not by tabrail-jump's regex | low | rejected | the hook writes epoch seconds; the fix adds a branch |
| working and idle ordered by `@claude_waits` | low | rejected | the matrix names the rule for every tier; nothing in the spec orders them otherwise |
| Page keys, Home, End, `g`, `G` | low | deferred | out of the spec's keys; `j`/`k` and the wheel reach every row |
| a dead panel is not respawned | low | deferred | as the placeholders; story 1's triage rejected rebuilding a degraded dashboard |
| wide characters counted as one column | low | rejected | the sidebar counts characters too (`draw::fit`); no new surface |
| `perf-test` DASH line crammed, fixed `sleep 3` | low | rejected | file held to 100 lines; the figures show a missing panel as a missing `panel=` |
| nothing asserts a fresh panel got no focus sequence | low | rejected | the tests assert the `❯` it shows, which is what a stray sequence would change |
| window id from tab-separated text (a folder name with newline and tabs) into `select-window -t` | medium | patch | `Select::go` sends only `@` and digits (unit test); the same line parsing and `select-window -t {id}` are the sidebar's (`model::tabs`, `drag.rs`): deferred |
| escape sequences in a topic, group or state (a branch name read from `.git/HEAD`) reach the terminal | medium | patch | `rows::clean` drops control characters (unit test); `name::label`/`branch` feed the sidebar the same way: deferred |
