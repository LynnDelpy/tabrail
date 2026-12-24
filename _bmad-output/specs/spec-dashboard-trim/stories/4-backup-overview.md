---
title: 'The backup panel lists overviews, the problems behind Enter'
type: 'feature'
created: '2026-12-23'
status: 'done'
baseline_commit: '5c7ddb4f354207d38b7cdab16080744d7ccde7d1'
route: ''
review_loop_iteration: 0
context:
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/SPEC.md'
  - '{project-root}/_bmad-output/specs/spec-dashboard-trim/trim-layout.md'
  - '{project-root}/_bmad-output/specs/spec-backup-panel/backup-layout.md'
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** The backup panel's list mixes a summary row per environment and kind with a row for every failed or late item, and says little (SPEC CAP-4). Lynn wants an overview, and the problems on a page of their own behind Enter.

**Approach:** The line format gains a kind, `item`: `item id name ref state since [url [note]]`, `ref` the id of the `backup` row it belongs to, `note` why, states and `since` as a `backup` row's; an item whose `ref` names no `backup` row is skipped, and a panel never lists an item in the list. The list is the `backup` rows (order and ages as now). Enter on a row that has items opens its page (`src/backup/open.rs`, `open/screen.rs`, as the CI panel's open run in spirit): the row's line on top, then its items, failed, late, running, each oldest first (mark, name, state, age, where there is room the note), `j` and `k` and the arrows scroll, Enter on an item puts its note and URL on the last row, `←` or Esc goes back with the selection kept (a grown panel's Esc is the page's). A row with no items keeps what Enter does now (its note and URL). The list's last row says `Enter: the N problems` while the selection has items and nothing else wants that row (stale, `+N more`, Enter's text win). A refresh that drops the open row closes the page.

## Boundaries & Constraints

**Always:**
- Files under 100 lines: `src/backup.rs` (89), `source.rs` (99), `rows.rs` (69), `select.rs` (79) have little room: new state in `open.rs` and `open/*.rs`, tests beside each. A panel with no `item` row, or a source that still prints item rows as `backup` rows, works as now.
- The table keeps `item` rows next to `backup` rows (ids unique per kind, the first stands, kept while the command fails, forgotten on another `@tabrail_backup`); counts (`stat`) are the source's.
- Ages count each second in the page; keys, press, wheel, focus and the dashboard's arrows work in the page as in the list (`input/go.rs`: `↑` on its first row goes to the panel above).
- The fake source (`test/tabrail-dash-backup-fake`) learns `item`; `tabrail-dash-backup-test` and `-keys` gain the page; README (line format, keys), AGENTS.md (the panel paragraph), `backup-layout.md` of spec-backup-panel is not rewritten (a note in this spec's memlog), CHANGELOG with a `Check:` bullet. Synthetic names only.

**Never:** a call to any service from a test; a new key beyond Enter, `←`, Esc; a change to what the source prints (story 5).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| List | 3 `backup` rows, 5 `item` rows | the 3 rows, no item, the title's counts | N/A |
| Enter, items | a row with 2 items | its page: the row, then the 2 items in order | N/A |
| Enter, none | a row with no item | its note and URL on the last row, as before | N/A |
| Item | Enter on an item | its note and URL on the last row | N/A |
| Back | `←` or Esc | the list, the selection on the same row | N/A |
| Grown | Alt+o, Enter, Esc | the page's Esc is the page's: `←` goes back, Esc gives the page | N/A |
| Orphan | an item whose ref names no row | skipped | N/A |
| Refresh | the open row gone from the answer | the list | N/A |
| Failing source | stale | the rows and items kept, stale on the last row | N/A |
| Old source | item rows as `backup` rows | listed as now | N/A |

</frozen-after-approval>

## Code Map

- `src/backup/parse.rs` (kinds `backup`, `stat`: add `item`), `rows.rs` (`Row`, `Table::update`, `view`), `select.rs` (keys, `text`), `screen.rs` (`screen`, `last`), `source.rs` (the table), `src/backup.rs` (`turn`: the page's draw and keys), `src/grown.rs` and `src/input/*` (Esc and `←`), tests `src/backup/*/tests.rs`, `test/tabrail-dash-backup-fake`, `-backup-test`, `-backup-test-keys`.

## Tasks & Acceptance

**Execution:**
- [x] The parser, the table, the page, the list's hint, the fake and the tests, README, AGENTS.md, CHANGELOG with the `Check:` bullet (with `@tabrail_backup` set to the fake: Enter on a row opens its items, `←` back).

**Acceptance Criteria:**
- Given the matrix, then each row as written, in the shell tests and the unit tests; the other panels as before.
- Given `window_layout` before and after opening a page, then it is equal.
- Given every file, then none is over 100 lines.

## Verification

**Commands:**
- `cargo test`; `test/tabrail-dash-backup-test`, `-keys` and the rest of the dashboard tests, one at a time, her groups hash unchanged around each; `DASH=1 tabrail-perf-test 5 75` against main: no regression.

## Implementation Notes

- **The change:** `src/backup/parse.rs` reads the kind `item` (ids unique per kind, `ref` trimmed); `rows.rs` keeps the items next to the backups in one table (`Row.item`, and `Row.items`, the count the table sets on a backup), `view()` is the backups only and `items(id)` the page's rows in the same order; `select.rs` (Enter on a row with items sets `want`, the keys and moves behind it are dropped); `open.rs` and `open/screen.rs` (new: the page, `ESC` and `esc`); `screen.rs` (`frame` is the list's and the page's, `Head`, the hint); `turn.rs` (new: `input`, `route`, `lines`, taken out of `backup.rs`, which is 82 lines now). `parse`, `answer` and `Table::update` keep their shapes, so `source.rs` (99 lines) is untouched. README, AGENTS.md, CHANGELOG with the `Check:` bullet; the fake source needed a comment only (it prints any kind it is given).
- **The page is the list's own `Select` over the items** (`Open { id, page: Select }` in `Panel.open`), so keys, the wheel, a press, the arrows (`↑` on the first item goes to the panel above), Enter's note and URL, the focus in and out and the scroll are the list's code, not a copy. The list's `Select` stands still underneath (its selection is the "kept" of the matrix) and `follow` keeps running on it. `←` and Esc (`ESC`, turned from `Key::Esc` by `open::esc` before `grown::leave` strips every Esc, only where the panel is not grown) are the way back; the keys behind it are the list's, its presses of that turn are dropped (no order against a key), the page's focus state and a move of the keyboard it asked for go to the list.
- **Read the spec one way (deviations):** (1) the page's last row says a dim `← back` where nothing else wants it (the layout sketch shows it; no key is new); (2) the list's hint `Enter: the N problems` shows whether or not the panel holds the keyboard (the selection exists either way; `Enter: the 1 problem` for one) and only where `last()` would print nothing (fresh, every row in view, no Enter text); (3) a row that a refresh leaves without items keeps its page open and empty (`no problems listed`), only a row that is gone closes it (the spec's words); (4) the page's first line shares its columns with the items (`frame` computes `widths` over both), so the state and age columns line up; (5) an `item` in the state `ok` is listed like the others (a source prints problems only; the panel does not filter); (6) the list is unchanged for a source that prints items as `backup` rows (a unit test and a shell check), and an answer of `item` lines alone is no answer (stale), where it would have emptied the list and looked fresh; (7) a press still only selects, in the list and on the page: Enter, `←` and Esc are the only keys that open and close it (no second-press open: the spec adds no key and the list never had one).
- **Widths, measured:** the page and the list read at both ends. A 28-column panel (an 80-column window): the mark, name, state and age for the items, the backup's own line cut the same way, no row over 27 columns (unit test, 28 and 30). A 66-column panel (160 columns): the note after the age, the backup's covers and note on its own line. The hint and `← back` are cut by `fit` at any width.
- **Limits:** `←` in the page is the way back, so it cannot move the keyboard to connections from there: back first (two presses). Esc is read as the page's way back by the last drawn `bar` (as the CI panel's open run does): an Esc in the same second as Alt+o still goes back. A partial answer (a failing command that printed something) updates and adds items as it does rows, so a page can keep an item of a backup that now reads ok until the next whole answer, with `stale` on its last row. An item whose backup is not in the answer is kept in the table and never shown.
- **Not changed:** `backup-layout.md` of spec-backup-panel (a note for the spec chat's memlog: its list sketch is superseded by `trim-layout.md`), vmConfig (story 5 prints the items), the git and CI panels (the item kind is the backup panel's).
- **Verification:** `cargo test` 534 + 7 (502 + 7 before). `test/tabrail-dash-backup-test` with its two sourced files, 66 checks (`-page`, new, is 25 of them), `-keys` not changed: its width sweep (60 to 231 columns) and height sweep (10 to 100 rows) still pin the 30 and 24 floors and the height cap. On the final code, one at a time with her groups hash `d42e44bd9c47` unchanged around each, no FAIL: `dash-test` 35, `dash-agents-test` 29, `dash-arrows-test` 32, `dash-ci-ctl-test` 15, `dash-ci-open-test` 47, `dash-ci-test` 32, `dash-conn-test` 65, `dash-git-test` 32, `dash-grow-test` 69, `dash-old-test` 9, `dash-row-test` 12. Perf, `DASH=1 tabrail-perf-test 5 75`, this head against the release tip 5c7ddb4 (not main: it isolates this story; the same deviation as story 3), ABBA and one more pair, six runs: switch 49, 39, 29 ms against 30, 30, 38, idle 0.73, 0.70, 0.73 % against 0.68, 0.77, 0.77, PSS 53.5 against 53.8 to 53.9 MiB; the load average ran from 0.5 to 7.7 and the switch time follows it, no sidebar code is in the diff: no regression. Scrub of the added lines: no hit. No leftover process. Not run: the whole suite (the story names the dashboard family), mutation runs, a real wheel event in the page.

## Review Triage Log

Three read-only reviewers (blind, edge-case, verification-gap), one round; findings that two or three of them filed are one row.

| Finding | Verdict | Route | Evidence / what was done |
|---|---|---|---|
| a page closed by a refresh (or by back) did not hand its focus state to the list: a stray or missing `❯` until the next focus event (blind, edge, gap) | low | patch | `lines` copies `page.has` when it closes the page; `turn/lines.rs` (a refresh after `Out`) and a shell check with the keyboard in another panel |
| presses and a boundary arrow in the same read as `←` or Esc: the presses went to the list, the page's asked move was lost (blind, edge) | low | patch | `route`: the presses of a closing turn are dropped, the asked move is carried; `turn/tests.rs` |
| an answer of items alone replaced the table: an empty list, a fresh mark (blind, edge) | medium | patch | `answer` needs a backup or a count; unit test |
| `Enter` then `→` or a boundary arrow: the page opens and the keyboard leaves (edge, blind) | low | patch | the `Err(dir)` arm is skipped while `want` is set; the comment says what is dropped; unit tests in `select/opens.rs` and `turn/tests.rs` |
| `turn.rs` had no unit tests, the back branch, the focus hand-off and a press in a grown page reached only by tmux (blind, gap) | medium | patch | `route` split from the tmux call; `turn/tests.rs` and `turn/lines.rs` build a `Panel` without tmux |
| the page's scroll height (`follow`) and the press's back-mark offset untested: every tested page fitted, no grown press (gap) | medium | patch | a 12-item page in 8 rows (unit) and a 40-item page in the real panel (`-page`: the rows in view, `+N more`, `j` past the end, a press in the grown page) |
| keys behind the way back were checked only in `Open::input` (gap) | low | patch | `turn/tests.rs` and a shell check of `←` and `j` in one `send-keys` |
| spec constraints with no check: ages each second in a page, another `@tabrail_backup` with a page open (blind) | medium | patch | both in `-page` (a page row's age 34, 35, 37 s; the page closes with the forgotten rows) |
| the wheel in the page, a page in 30 columns (blind) | low | dismiss | the wheel is `Key::Up` and `Key::Down` (`input/keys` tests), the same keys as `j` and `k`; 28 and 30 columns are a unit test |
| the page's first line did not share its columns with its items (blind) | low | patch | `Head::Row`: `frame` computes the widths over the line and the items; a unit test compares the columns |
| the hint shows without the keyboard (blind) | low | dismiss | the spec: "while the selection has items and nothing else wants that row"; with no pointer drawn it reads as the summary of the first (worst) row; recorded above |
| nothing tells that a backup has items when `+N more`, stale or an unselected row hide the hint (blind) | low | defer | the spec's design: the list is an overview, the title counts and the backup's own note say it; a per-row marker is a spec change: for the spec chat |
| an item whose backup is not there vanishes silently (blind, edge) | low | dismiss | the spec says skipped; stored, never counted or shown; the source's own tests (story 5) pin its refs |
| the mouse has no way into the page (blind) | low | defer | the spec adds no key and the list opens nothing on a press; README says the page is opened and left by keys; a second-press open would be a spec change |
| `ok` items count as problems (blind) | low | dismiss | the spec: "states and `since` as a `backup` row's"; the source prints problems only; the README says so |
| `Row` carries `items` for items too: an invariant unenforced (blind) | low | patch | a rows test: no item has items |
| Esc right after Alt+o, before the redraw, goes back instead of giving the dashboard page back (edge) | low | dismiss | the last drawn `bar` is what the CI panel's `Select::esc` reads too; a second at most |
| `-page` used `check` with long `&&` chains, an unused `now`, a `g` that clobbers the sourced file's (blind, edge) | low | patch | `checkp` where there are three parts or more, the two removed |
| README test table: "the next one with five" read wrong, the new files not named, `backup.rs`'s doc did not mention the page (blind) | low | patch | the table, the Files table and the module doc say what is there; "the dashboard page" where it is the dashboard's |
| story deliverables not in the diff: tasks, notes, verification, the memlog note (blind) | low | patch | this file; the memlog is the spec chat's: the note is in the report |
