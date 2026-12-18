---
title: 'Arrow keys move between the panels'
type: 'feature'
created: '2026-12-18'
status: 'ready-for-dev'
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
- [ ] `src/input/keys.rs` (+ tests) -- `Left`, `Right` and arrow-only `Up`/`Down` variants; `j`/`k`/wheel unchanged; every match updated.
- [ ] the three panels' select code and loops -- edge test before `pick`, a request to move; one shared place for "ask tmux to go" (a new small module; `control.rs` 89, `main.rs` 96).
- [ ] new sourced `tabrail-dash-go` (name free) and a `tabrail-dash go PANE left|right|up|down` entry -- geometry, lock, `select-pane`, skips.
- [ ] `test/tabrail-dash-test-arrows` (new, sourced by `tabrail-dash-test` or run on its own), `README.md`, `AGENTS.md`, `CHANGELOG.md`.

**Acceptance Criteria:**
- Given the keyboard in the agents panel of a five-or-four-panel page and no mouse event, then `→` moves it to CI, `→` again goes on to git where one exists and otherwise stops at the row's end; `↓` on the last row moves it to connections; `↑` on connections' first row moves it back; every move shows in `#{pane_active}` and in what the panels were told.
- Given `j` on the last row or `k` on the first, then the keyboard stays in the panel.
- Given `→` in connections, then btop holds the keyboard and reads its own arrows; Alt+e moves on to agents.
- Given a grown panel, then the arrows move no keyboard; the sidebar and the reader bar never get it; a killed panel is skipped.

## Verification

**Commands:**
- `cargo test`; `./test/tabrail-dash-test`, `tabrail-dash-agents-test`, `tabrail-dash-ci-test`, `tabrail-dash-conn-test`, `tabrail-dash-grow-test`, `tabrail-dash-system-test`, the new arrows test, one at a time -- expected: no FAIL.
