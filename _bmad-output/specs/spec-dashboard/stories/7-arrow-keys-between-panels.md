---
title: 'Arrow keys move between the panels'
type: 'feature'
created: '2026-12-18'
status: 'done'
baseline_commit: 'dce4fbf76ecdc594c978844f0db9637dda468cd3'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard/dashboard-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The only way between the dashboard's panels is Alt+e (next in a fixed order) or a click; Lynn wants to walk the page with the arrow keys (SPEC CAP-8).

**Approach:** The agents, CI and connections panels read `←` `→` and, at their first or last row, `↑` `↓` themselves and ask tmux to move the keyboard to the neighbouring panel by where the panels sit on the page. btop is entered by the same keys from its neighbours and left, as before, by Alt+e, the Ctrl+Space menu's `n` or a click.

## Boundaries & Constraints

**Always:**
- No bare arrow in the root table (AGENTS.md): the panels read the keys; tmux only moves the keyboard.
- The arrow keys cross to another row; `j`, `k` and the wheel do not (they are the same `Key::Up`/`Down` today: give the arrows their own variants and keep `j`/`k`/wheel in the panel). The test for "first row" or "last row" comes before the move (`pick` clamps); no rows means both edges.
- The neighbour is found by geometry among panes with `@dash_panel` of this window (`list-panes -F '#{pane_id} #{@dash_panel} #{pane_left} #{pane_top} #{pane_width} #{pane_height}'`): the panel whose cells touch in that direction, the one overlapping most when several. A closed panel is skipped, the sidebar and the reader bar are never a target (a plain `select-pane -L` lands in the sidebar), no wrap at the page's edge.
- The move is one `select-pane` run by a new sourced bash function (`tabrail-dash` is at 91 lines: a new file, like `tabrail-dash-grow`), under the dashboard's flock, asked by the panel through the hub as `grown.rs` asks `tabrail-dash shrink` (`run-shell -b`). `window-pane-changed[51]` then tells the panels (`ESC [ I`, `ESC [ O`); the move itself sends nothing.
- A grown panel (`@dash_big`) has no neighbour: arrows do nothing between panels.
- btop keeps every key as its own (never in `@dash_told`); the README says how it is left.
- Files under 100 lines (`input/keys.rs` 74, `agents/select.rs` 71, `ci/select.rs` 52, `conn/select.rs` 77; `conn.rs` 99 and `main.rs` 96 have no room).
- README and AGENTS.md (keys, the new file), CHANGELOG.md line and `Check:` bullet; tests on throwaway servers, every key a real one, no mouse event.

**Never:** a root binding on a bare arrow; a pane outside the dashboard receiving the keyboard; a change to btop's keys; wrap-around; the focus order of Alt+e changing.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Sideways | keyboard in CI, `→` or `←` | the panel beside it in the row holds the keyboard, told by the hook | at the row's end: nothing |
| Down from a panel | `↓` on the last row (or with no rows) of agents | the panel below holds the keyboard (connections) | `j` on the last row only stays |
| Up | `↑` on the first row of connections | the panel above (agents) | `k` and the wheel stay |
| Into btop | `→` in connections | btop holds the keyboard, panels told out | btop's arrows are its own from here |
| Out of btop | Alt+e, menu `n`, a click | as before | N/A |
| Grown | arrows with the CI panel grown | rows only, no move | N/A |
| Closed panel | git or CI panel killed | its neighbour is skipped to the next one in that direction | none in that direction: nothing |
| Hidden or restarted page | `tabrail-dash restart` | arrows work after it | N/A |

</frozen-after-approval>

## Code Map

- `src/input/keys.rs` (74) -- `Key` is `Up, Down, Enter, Esc, In, Out` (:12-19); `parse` (:37); arrows ESC [ A/B are `Up`/`Down` (:26-27) as `j`/`k` (:41-42) and the wheel (:29-30); ESC [ C and ESC [ D fall to `_ => None` (:32) and are consumed whole (:51). A new variant breaks every exhaustive match: `agents/select.rs:23`, `ci/select.rs:23`, `conn/select.rs:25`, `input/tests.rs:8` (`pump/tests.rs:23-28` has `_`).
- `src/agents/select.rs` (71), `src/ci/select.rs` (52), `src/conn/select.rs` (77) -- row selection; `pick` clamps (`agents/select.rs:46`, `conn/select.rs:48`, `ci/select.rs:35`). `ci::Select::input(Vec<Key>, rows)` takes no `Tmux` (`ci/select.rs:21`, `ci.rs:68`; pure unit tests `ci/select/tests.rs:18-72`): return a request to the caller or add the handle. Agents and conn take `&mut Tmux`.
- `src/grown.rs` (47) -- `split` strips Esc before the select code runs (:30-31), `leave` (:40-42) runs `tabrail-dash shrink` through `run-shell -b`: the precedent for a panel asking a script. The panel needs its window id: `agents.rs:35-37`, `ci.rs:38-40`, `conn.rs:42-44` read it at start, only `Shown` keeps it (`shown.rs:18`).
- `src/control.rs` -- `Tmux::ask` sends `C cmd` to the hub (:50, `link.rs:37`, `hub.rs:84`, `hub/state.rs:50`). A pane id is validated before use as `agents/select.rs:66` does (`is_id`: a newline would inject a second command).
- `tabrail-dash` (91) -- `focus` (:66-76) calls `shrink` first, picks the next existing panel, runs under `lock` (:87); `PANELS` (:21). `tabrail-dash-grow` (63) -- the model for a sourced file. `tabrail-dash.tmux:34-36` -- `window-pane-changed[51]` tells every `@dash_told` pane (agents, ci, conn; btop not).
- The panels stand-in `tabrail-dash-panel` reads only ESC [ I/O (:24-28); `tabrail-dash-test:45` swaps it in for ci and conn: tests of arrows use the real binary.
- Tests asserting the focus order stay as they are (Alt+e is unchanged): `tabrail-dash-test-keys:8,18`, `-ci-test-keys:21-24`, `-agents-test-keys:22-23`, `-grow-test-more:53-54`.

## Tasks & Acceptance

**Execution:**
- [x] `src/input/keys.rs` (+ tests) -- `Left`, `Right` and arrow-only `Up`/`Down` variants; `j`/`k`/wheel unchanged; every match updated.
- [x] the three panels' select code and loops -- edge test before `pick`, a request to move; one shared place for "ask tmux to go" (a new small module; `control.rs` 89, `main.rs` 96).
- [x] new sourced `tabrail-dash-go` (name free) and a `tabrail-dash go PANE left|right|up|down` entry -- geometry, lock, `select-pane`, skips.
- [x] `test/tabrail-dash-test-arrows` (new, sourced by `tabrail-dash-test` or run on its own), `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given the keyboard in the agents panel of a five-or-four-panel page and no mouse event, then `→` moves it to CI, `→` again goes on to git where one exists and otherwise stops at the row's end; `↓` on the last row moves it to connections; `↑` on connections' first row moves it back; every move shows in `#{pane_active}` and in what the panels were told.
- Given `j` on the last row or `k` on the first, then the keyboard stays in the panel.
- Given `→` in connections, then btop holds the keyboard and reads its own arrows; Alt+e moves on to agents.
- Given a grown panel, then the arrows move no keyboard; the sidebar and the reader bar never get it; a killed panel is skipped.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-dash-test`, `tabrail-dash-agents-test`, `tabrail-dash-ci-test`, `tabrail-dash-conn-test`, `tabrail-dash-grow-test`, `tabrail-dash-system-test`, the new arrows test, one at a time -- expected: no FAIL.

## Implementation Notes

- **Process:** implemented inline, not through the step-03 subagent (the tests run one at a time with the groups file hashed around each, and
  the story's Verification names them); the reviewers are read-only subagents.
- **Keys (`input/keys.rs`):** `Up` and `Down` stay `k`, `j` and the wheel; the arrows are `ArrowUp`, `ArrowDown`, and the new `Left`, `Right`. Every
  exhaustive match got the four arms (`input/tests.rs`; `input/pump/tests.rs` reads `ESC [ B` as `arrow-down` now).
- **Routing (`input/go.rs`, new, 39 lines):** `route(key, at, len)` returns `Ok(key)` (an arrow with a row to step to is `Up` or `Down`, anything else
  itself) or `Err(Dir)`; `←`/`→` always, `↑` at row 0, `↓` at `at + 1 >= len` (no rows is both). The test is made before `pick` clamps, per key, so a
  held arrow steps and then asks. `ask` sends `run-shell -b -t PANE "…/tabrail-dash go '#{pane_id}' DIR"` (the format expands to the asking pane, as
  `grown::leave` does for the window). Each `Select` has `pub toward: Option<Dir>`; its panel's loop asks after `input` (one line each; `conn.rs` stays at 99
  by merging two `use` lines). `ci::Select::input` stays pure (no `Tmux`), so its routing has unit tests (`ci/select/tests.rs`).
- **`tabrail-dash-go` (new, sourced; `tabrail-dash go PANE DIR` under `lock`):** one `display` reads active, grown, panel, window and cells; then `list-panes -f
  '#{@dash_panel}'` and the neighbour is the pane whose near edge is one border cell away (`left + width + 1`, …) sharing most cells (the first of equals,
  in pane order). The sidebar, reader bar and corner have no `@dash_panel` and are never listed. A grown panel and a pane that is no longer the active one (a key
  typed ahead, an Alt+e since) do nothing, so a late request cannot take the keyboard back. A killed panel is not listed, its space went to a neighbour.
- **Typed behind a move, and held arrows:** once a batch of keys holds a move request, the steps and Enter behind it are not this panel's (an Enter typed after `→`
  would switch a tab from the panel being left) and the first request stands; `In`, `Out` and Esc still count. `go::ask` drops the same request within a quarter
  second of the last (`due`, pure and tested): a held arrow at an edge with nothing beyond it was a bash, a flock and two tmux calls thirty times a second.
- **Deviations, two tests changed:** (1) `tabrail-dash-ci-test-keys` pressed `Down` three times from row 2 of four rows and `Up` five times, counting on the arrows
  holding at the ends. Past an end an arrow now goes to the next panel (the story's intent), so it presses `Down Down j` and `Up Up Up k k`: the same marks (last
  row, first row), the holds shown by `j` and `k`. (2) `tabrail-dash-ci-test`'s "no rows" check pressed `Down Up` too, and with no rows an arrow is an edge and
  takes the keyboard on (the matrix: no rows means both edges): it now presses `j k Enter` and says where the arrows are tested. The `-agents` and `-conn` key
  tests pass unchanged. (3) The test is `test/tabrail-dash-arrows-test` (a main, run on its own), not `tabrail-dash-test-arrows`: the repo's `-test-NAME` files are
  the sourced halves of a main, and this one needs the real CI and connections panels where `tabrail-dash-test` swaps stand-ins in.
- **Test:** `test/tabrail-dash-arrows-test` (new, standalone: the dash test swaps stand-ins for CI and connections, these need the real panels), 26 checks with the reader bar
  kept so that it can be shown never to get the keyboard. A move and its next key are sent apart: one `send-keys` with both reaches the old panel.
- **Public repo:** synthetic names only (`repo-a`, `wA`); no ssh, no network, no CI contacted.

## Review Triage Log

Three layers (blind, edge-case, verification-gap) on one diff (the story file left out, as the claims go to the edge-case layer alone); every finding has one row. No
intent_gap or bad_spec: the frozen text is followed, the deviations are in the Implementation Notes. "patch" is done in this branch.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| `ci/select/tests.rs` 101 lines (blind, edge) | medium | patch | the rule is under 100: the file is back to its 74 lines, the arrow tests are in `ci/select/toward.rs` |
| `key Left Left` in one `send-keys`: the second reaches CI and is dropped by the guard, the sidebar-never-a-target path unexercised (blind, edge, gap) | medium | patch | sent apart: `← back to agents`, then `← again` with `stray` empty |
| the guard "a pane that no longer has the keyboard" and a bad pane id or direction untested (blind, gap) | medium | patch | the arrows test calls `tabrail-dash go` for CI's pane while agents holds the keyboard, with `%1; x` and with `sideways`: nothing moves |
| "most cells shared wins" never separated from "first touching wins" (gap) | medium | patch | connections squeezed to 6 columns, `↓` from agents goes to system (second in pane order, most cells); the width put back |
| no test for `↓` from CI into btop, or `↑` at CI's top (blind, edge) | low | patch | both are checks of the arrows test now |
| CHANGELOG `Check:` walk cannot be done (arrows are btop's) (blind) | medium | patch | `→ (CI), ↓ (btop), Alt+e (agents), ↓ (connections), ↑ (agents)` |
| README arrows text spliced into the Alt+e paragraph, over-long (blind) | low | patch | its own bullet, saying once that an arrow steps while a row is left |
| "a closed panel is skipped" has no skip logic (blind) | low | patch | tmux gives a closed panel's space to a neighbour, which touches and is found: README says so; the killed-panel checks stay |
| README names a Ctrl+Space menu the repo does not ship (blind) | low | patch | README and the script say Alt+e, a click or a menu entry of one's own running `tabrail-dash focus`; the CHANGELOG, for Lynn, keeps her menu's `n` |
| keys behind a move request still run in the panel being left; the second request overwrites the first (blind, edge) | medium | patch | the steps and Enter behind a request are dropped, the first request stands, In/Out/Esc still count (`ci/select/toward.rs`); the other two selects have the same lines |
| a held arrow at an edge spawns a process chain per repeat (blind, edge) | medium | patch | `go::ask` drops the same ask within 250 ms (`due`, unit-tested) |
| `ci-test` "no rows: ... the arrows do nothing" is stale (gap, edge) | medium | patch | the arrows leave that line, the label points to the arrows test |
| the removed arrow-hold check of `ci-test-keys` leaves CI's up and down routing to unit tests (edge) | low | patch | `↑` at CI's top and `↓` from its last row are end-to-end checks of the arrows test now |
| `Key` has no `Debug`, so the tests assert without values (blind) | low | patch | `#[derive(Debug)]`, the assertions of the routing tests are `assert_eq!` where they compare a `Dir` |
| `span` and `go` generic, `span` sets `ov` by dynamic scope, the tie-break unnamed (blind) | low | patch | `go_span`, commented as the caller's `$ov`, the tie-break named in the header (`go` stays: it is the verb as `grow` and `focus` are) |
| README has no row for `src/input/go.rs` (blind) | low | patch | the arrows bullet names `src/input/go.rs`; the Files table lists no sub-module of `src/` |
| the diff left out the story file (blind) | false | reject | by design: the claims go to the edge-case layer alone |
| routing triplicated, dead arms `{}` swallow a key if `route` changes (blind) | low | reject | the three selects already repeat In/Out/Esc; the arm says `routed above`; a panic in a panel for a changed enum is worse than a dropped key |
| `go::ask` runs although the panel is grown or nothing lies that way (blind) | low | reject | the script is the one authority (`@dash_big`, geometry) and `due` bounds the cost |
| `conn.rs` import merge is churn (blind) | low | reject | needed: `conn.rs` is at 99 lines and the loop needs the one it gained |
| agents and conn `Select::input` wiring has no unit test (gap) | low | reject | both take a `Tmux`; the route and the CI select (same lines) are unit tests, `↓`/`→` of agents and `↑`/`→` of connections are end-to-end checks |
| test file named `tabrail-dash-arrows-test`, not the Task's `tabrail-dash-test-arrows` (edge) | low | reject | documented deviation (3) in the Implementation Notes |
| `agents.rs` waits its 500 ms with a key pending (edge) | low | defer | pre-existing (the agents loop never had the `t.keys.is_empty()` guard ci and conn have); `deferred-work.md` |
